use crate::{Command, Context, Event, downloads, loading, sessions};
use ytnative_storage::account::discover_browsers;
use ytnative_youtube::innertube;

mod account;
mod desktop;
mod library;
mod media;
mod thumbnails;

pub(crate) use desktop::show_notification;

pub(super) async fn handle(command: Command, context: Context) {
    match command {
        Command::MarkWatched { id, session } => account::mark_watched(&context, id, session).await,
        Command::Load {
            slot,
            generation,
            request,
            allow_probe,
        } => loading::start(&context, slot, generation, request, allow_probe),
        Command::LoadPlaylistMore {
            generation,
            id,
            more,
        } => media::playlist_more(&context, generation, id, more).await,
        Command::LoadDetails {
            generation,
            id,
            allow_probe,
        } => media::details(&context, generation, id, allow_probe).await,
        Command::LoadExtras {
            generation,
            id,
            language,
        } => media::extras(&context, generation, id, language).await,
        Command::LoadCaptionTracks { id, languages } => {
            media::caption_tracks(&context, id, languages).await
        }
        Command::LoadCaptions { id, track } => media::captions(&context, id, track).await,
        Command::LoadComments {
            generation,
            key,
            video_id,
            token,
            allow_probe,
            visitor_data,
        } => {
            media::comments(
                &context,
                generation,
                key,
                video_id,
                token,
                allow_probe,
                visitor_data,
            )
            .await
        }
        Command::Suggest(query) => match innertube::suggestions(&context.rp, &query).await {
            Ok(items) => context.send(Event::Suggestions { query, items }),
            Err(error) => log::warn!("search suggestions failed: {error}"),
        },
        Command::LookUpStreams { id, resolution } => {
            media::look_up_streams(&context, id, resolution).await
        }
        Command::LookUpSignedIn { id, resolution } => {
            media::look_up_signed_in(&context, id, resolution).await
        }
        Command::LoadNextShorts(after) => {
            let shorts = innertube::next_shorts(&context.rp, &after)
                .await
                .unwrap_or_else(|error| {
                    log::warn!("loading the next Shorts failed: {error}");
                    Vec::new()
                });
            context.send(Event::NextShorts { after, shorts });
        }
        Command::LoadSegments(id) => media::segments(&context, id).await,
        Command::DeArrow { video_id, consent } => thumbnails::dearrow(context, video_id, consent),
        Command::LoadRating(id) => account::load_rating(&context, id).await,
        Command::Rate {
            id,
            rating,
            previous,
        } => account::rate(&context, id, rating, previous).await,
        Command::LoadSaveTargets(id) => account::save_targets(&context, id).await,
        Command::SetSaved {
            id,
            playlist,
            saved,
        } => account::set_saved(&context, id, playlist, saved).await,
        Command::ImportTakeout { picked, revision } => {
            library::import_takeout(&context, picked, revision).await
        }
        Command::ExportLibrary(picked, library) => {
            library::export_library(&context, picked, library).await
        }
        Command::ExportOpml(picked, subscriptions) => {
            library::export_opml(&context, picked, subscriptions).await
        }
        Command::ImportBackup { picked, revision } => {
            library::import_backup(&context, picked, revision).await
        }
        Command::MergeImport {
            library,
            import,
            revision,
        } => library::merge_import(&context, library, import, revision).await,
        Command::AddAccount { account, method } => sessions::add(&context, account, method).await,
        Command::OpenSignInWindow(browser) => sessions::open_window(&context, browser),
        Command::CancelSignInWindow => context.sign_in_window.cancel(),
        Command::Switch(account) => sessions::switch(&context, account).await,
        Command::SignOut => {
            innertube::sign_out(&context.rp).await;
            context.send(Event::SignedOut);
        }
        Command::ResetSession => {
            innertube::sign_out(&context.rp).await;
        }
        Command::RemoveAccount(id) => sessions::remove(&context, id).await,
        Command::SetAlertsEvery(minutes) => desktop::set_alerts_every(&context, minutes).await,
        Command::Notify { videos, language } => desktop::notify(videos, language),
        Command::SaveLibrary(library) => {
            context.library_saves.send_modify(|slot| {
                slot.save_seq = slot.save_seq.wrapping_add(1);
                slot.value = Some(*library);
            });
        }
        Command::SaveSettings(settings) => {
            context.settings_saves.send_modify(|slot| {
                slot.save_seq = slot.save_seq.wrapping_add(1);
                slot.value = Some(*settings);
            });
        }
        Command::SaveDownloads(downloads) => {
            context.downloads_saves.send_modify(|slot| {
                slot.save_seq = slot.save_seq.wrapping_add(1);
                slot.value = Some(*downloads);
            });
        }
        Command::Download(job) => {
            let _ = context
                .downloads_cmd
                .send(downloads::ManagerCommand::Enqueue(job));
        }
        Command::DownloadControl(control) => {
            let _ = context
                .downloads_cmd
                .send(downloads::ManagerCommand::Control(control));
        }
        Command::CheckDownloadTools => {
            let _ = context
                .downloads_cmd
                .send(downloads::ManagerCommand::CheckTools);
        }
        Command::DeleteDownload { id, files, partial } => {
            let _ = context
                .downloads_cmd
                .send(downloads::ManagerCommand::Delete { id, files, partial });
        }
        Command::AcknowledgeDownloadOutcome(id) => {
            let _ = context
                .downloads_cmd
                .send(downloads::ManagerCommand::AcknowledgeOutcome(id));
        }
        Command::ShowInFolder(path) => {
            let result = tokio::task::spawn_blocking(move || downloads::open_in_folder(&path))
                .await
                .unwrap_or(Err("Could not open the download folder."));
            if let Err(message) = result {
                log::warn!("could not open the download folder");
                context.send(Event::Notice(message.to_owned()));
            }
        }
        Command::PickDownloadFolder(picked) => {
            if let Some(handle) = picked.await {
                context.send(Event::DownloadFolderPicked(handle.path().to_path_buf()));
            }
        }
        Command::LoadBrowserProfiles => {
            let (browsers, profiles) = tokio::task::spawn_blocking(discover_browsers)
                .await
                .unwrap_or_default();
            context.send(Event::BrowserProfiles { browsers, profiles });
        }
        Command::DeArrowThumbnails { urls, consent } => {
            thumbnails::dearrow_thumbnails(&context, urls, consent)
        }
        Command::CacheThumbnails(urls) => thumbnails::cache(&context, urls),
    }
}
