Pod::Spec.new do |s|
  s.name           = 'Quicdrop'
  s.version        = '1.0.0'
  s.summary        = 'Native QuicDrop daemon for the mobile app'
  s.description    = 'Starts the Rust QuicDrop daemon in-process and exposes its loopback API to JavaScript.'
  s.author         = ''
  s.homepage       = 'https://github.com/mrrizkin/quicdrop'
  s.platforms      = {
    :ios => '16.4',
    :tvos => '16.4'
  }
  s.source         = { git: '' }
  s.static_framework = true

  s.dependency 'ExpoModulesCore'

  # Uniffi emits the Swift bindings and the C module map into Generated/, and the Rust
  # static libraries into libs/; scripts/mobile-native.sh produces both.
  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
    'SWIFT_INCLUDE_PATHS' => '"${PODS_TARGET_SRCROOT}/Generated"',
  }

  s.preserve_paths = "Generated/**/*", "libs/**/*"
  s.vendored_frameworks = "libs/qd_mobile.xcframework"
  s.source_files = "**/*.{h,m,mm,swift,hpp,cpp}"
end
