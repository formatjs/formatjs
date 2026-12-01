require "fileutils"
require "json"
require "open3"

package = JSON.parse(File.read(File.join(__dir__, "package.json")))
ensure_sdk = File.join(__dir__, "scripts", "ensure-sdk.mjs")

# Resolve or download the verified Apple SDK into a package-local path so
# CocoaPods source_files can reference its Temporal C++ JSI adapter directly.
sdk_stdout, sdk_stderr, sdk_status = Open3.capture3("node", ensure_sdk, "apple")
unless sdk_status.success?
  raise "FormatjsHermesTemporal: failed to resolve Apple SDK:\n#{sdk_stderr}"
end
sdk_path = sdk_stdout.strip

sdk_local = File.join(__dir__, "sdk", "apple")
FileUtils.rm_rf(sdk_local)
FileUtils.mkdir_p(File.join(sdk_local, "src"))
FileUtils.cp(File.join(sdk_path, "src", "temporal.cpp"), File.join(sdk_local, "src", "temporal.cpp"))
FileUtils.cp(File.join(sdk_path, "src", "temporal.inc"), File.join(sdk_local, "src", "temporal.inc"))
FileUtils.cp_r(File.join(sdk_path, "include"), File.join(sdk_local, "include"))

Pod::Spec.new do |s|
  s.name         = "FormatjsHermesTemporal"
  s.version      = package["version"]
  s.summary      = package["description"]
  s.homepage     = package["homepage"]
  s.license      = package["license"]
  s.authors      = package["author"]
  s.platforms    = { :ios => "15.1", :osx => "11.0" }
  s.source       = { :git => "https://github.com/formatjs/formatjs.git", :tag => "formatjs-hermes-intl_v#{package.dig("formatjs", "sdkVersion")}" }

  s.source_files = [
    "cpp/*.{h,cpp}",
    "ios/*.{h,mm}",
    "sdk/apple/src/temporal.cpp"
  ]
  s.frameworks = "CoreFoundation"

  s.pod_target_xcconfig = {
    "HEADER_SEARCH_PATHS" => "\"$(PODS_TARGET_SRCROOT)/cpp\" \"$(PODS_TARGET_SRCROOT)/sdk/apple/include\" \"$(PODS_TARGET_SRCROOT)/sdk/apple/src\"",
    "CLANG_CXX_LANGUAGE_STANDARD" => "c++20",
    "OTHER_CPLUSPLUSFLAGS" => "$(inherited) -fexceptions"
  }

  s.xcconfig = {
    "FORMATJS_HERMES_TEMPORAL_LDFLAGS[sdk=iphoneos*][arch=arm64]" => "\"#{sdk_path}/lib/aarch64-apple-ios/libformatjs_intl_hermes.a\" -lresolv",
    "FORMATJS_HERMES_TEMPORAL_LDFLAGS[sdk=iphonesimulator*][arch=arm64]" => "\"#{sdk_path}/lib/aarch64-apple-ios-sim/libformatjs_intl_hermes.a\" -lresolv",
    "FORMATJS_HERMES_TEMPORAL_LDFLAGS[sdk=iphonesimulator*][arch=x86_64]" => "\"#{sdk_path}/lib/x86_64-apple-ios/libformatjs_intl_hermes.a\" -lresolv",
    "FORMATJS_HERMES_TEMPORAL_LDFLAGS[sdk=macosx*][arch=arm64]" => "\"#{sdk_path}/lib/aarch64-apple-darwin/libformatjs_intl_hermes.a\" -lresolv",
    "FORMATJS_HERMES_TEMPORAL_LDFLAGS[sdk=macosx*][arch=x86_64]" => "\"#{sdk_path}/lib/x86_64-apple-darwin/libformatjs_intl_hermes.a\" -lresolv",
    "OTHER_LDFLAGS" => "$(inherited) $(FORMATJS_HERMES_TEMPORAL_LDFLAGS)"
  }

  install_modules_dependencies(s)
end
