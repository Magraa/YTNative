"""A downward edge can still give a crate a capability it must not own."""

import re
from pathlib import Path

from rust_scan import line, production_sources

HTTP = {'ytnative-http', 'reqwest', 'ureq', 'hyper', 'hyper-util', 'isahc', 'surf', 'curl'}
GUI = {'egui', 'eframe', 'egui_extras', 'winit', 'wgpu', 'glow', 'ytnative-appearance'}
RUNTIME = {'tokio', 'smol', 'async-std', 'async-executor'}
CREDENTIALS = {'keyring', 'keyring-core', 'zbus-secret-service-keyring-store',
               'apple-native-keyring-store', 'windows-native-keyring-store'}
DENIED = {
    'ytnative-i18n': HTTP | GUI | RUNTIME | CREDENTIALS,
    'ytnative-core': HTTP | GUI | RUNTIME | CREDENTIALS | {'directories', 'rusqlite', 'sled'},
    'ytnative-logic': HTTP | GUI | RUNTIME | CREDENTIALS | {'ytnative-desktop'},
    'ytnative-storage': HTTP | (GUI - {'ytnative-appearance'}),
    'ytnative-http': CREDENTIALS | GUI | {'ytnative-storage'},
    'ytnative-desktop': CREDENTIALS,
    'ytnative-youtube': CREDENTIALS,
    'ytnative-app': HTTP | RUNTIME | CREDENTIALS | {'notify-rust'},
    'ytnative-ui': HTTP | RUNTIME | CREDENTIALS | {'ytnative-backend', 'duct', 'subprocess'},
    'ytnative-appearance': HTTP | RUNTIME | CREDENTIALS | {'ytnative-youtube', 'rustypipe'},
    'ytnative-mpv': HTTP | RUNTIME | CREDENTIALS,
}
IO = re.compile(r'\bstd\s*::\s*(?:(?:fs|net|process)\b|\{[^}]*\b(?:fs|net|process)\b)')


def check(root, packages, sources):
    for package in packages:
        name = package['name']
        denied = DENIED.get(name, set())
        for dep in package['dependencies']:
            # Storage tests exercise the egui types serialized in the settings.
            if name == 'ytnative-storage' and dep['kind'] == 'dev' and dep['name'] == 'egui':
                continue
            if dep['name'] in denied:
                path = Path(package['manifest_path']).relative_to(root)
                yield f"{path}:1: {name} must not depend directly on {dep['name']}; move the operation to its owner"
    for path, text, code in production_sources(sources):
        if path.startswith(('crates/ytnative-core/src/', 'crates/ytnative-logic/src/')):
            for match in IO.finditer(code):
                yield f'{path}:{line(text, match.start())}: move {match[0]} I/O out of pure domain code'
