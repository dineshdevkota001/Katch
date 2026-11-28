desktop_file = i18n.merge_file(
  input: 'com.dineshdevkota001.katch.desktop.in',
  output: 'com.dineshdevkota001.katch.desktop',
  type: 'desktop',
  po_dir: '../po',
  install: true,
  install_dir: get_option('datadir') / 'applications',
)

desktop_utils = find_program('desktop-file-validate', required: false)
if desktop_utils.found()
  test('Validate desktop file', desktop_utils,
    args: [desktop_file],
  )
endif

appstreamcli = find_program('appstreamcli', required: false)
if appstreamcli.found()
  test('Validate appstream file', appstreamcli,
    args: ['validate', '--no-net', '--explain',
      appstream_metainfo],
  )
endif

# D-Bus activation: required because the desktop file sets DBusActivatable=true.
# Without this, launching from Shell/the app grid silently does nothing.
configure_file(
  input: 'com.dineshdevkota001.katch.service.in',
  output: 'com.dineshdevkota001.katch.service',
  configuration: {'bindir': get_option('prefix') / get_option('bindir')},
  install_dir: get_option('datadir') / 'dbus-1' / 'services',
)

subdir('icons')
