"""Cross-compiled Rust archives for the standalone Hermes SDK."""

load("@with_cfg.bzl", "with_cfg")

_HOSTS = [
    "linux_aarch64",
    "linux_x86_64",
    "macos_aarch64",
    "macos_x86_64",
    "windows_aarch64",
    "windows_x86_64",
]

_ALL_LOCALES = ["*"]

# Keep opt-level=3 (-c opt) for zero runtime regression; -Copt-level=s slows
# Locale hot paths ~2.2x. panic=abort + codegen-units=1 + thin LTO cut code,
# unwind tables, and staticlib size without hurting runtime throughput.
_SIZE_RUSTC_FLAGS = [
    "-Cpanic=abort",
]

def _with_release_size(builder):
    return builder.set(
        "compilation_mode",
        "opt",
    ).set(
        Label("@rules_rust//rust/settings:lto"),
        "thin",
    ).set(
        Label("@rules_rust//rust/settings:codegen_units"),
        1,
    ).extend(
        Label("@rules_rust//rust/settings:extra_rustc_flags"),
        _SIZE_RUSTC_FLAGS,
    )

def _with_locales(builder, locales):
    if locales != None:
        return builder.set(Label("//crates/intl_data:locales"), locales)
    return builder

def _archive(platform, llvm_target, locales = None):
    builder = _with_release_size(with_cfg(native.filegroup)).set(
        "platforms",
        [Label(platform)],
    ).extend(
        "extra_toolchains",
        [Label("@llvm//toolchain:%s_to_%s" % (host, llvm_target)) for host in _HOSTS],
    ).set(
        Label("@llvm//config:experimental_stub_libgcc_s"),
        True,
    ).set(
        Label("@llvm//config/bootstrap:experimental_stub_libgcc_s"),
        True,
    )
    return _with_locales(builder, locales).build()

def _android_archive(platform, locales = None):
    builder = _with_release_size(with_cfg(native.filegroup)).set(
        "platforms",
        [Label(platform)],
    )
    return _with_locales(builder, locales).build()

def _ios_archive(platform, ios_target, locales = None):
    builder = _with_release_size(with_cfg(native.filegroup)).set(
        "platforms",
        [Label(platform)],
    ).extend(
        "extra_toolchains",
        [Label("//tools/apple_archive:linux_" + host + "_to_" + ios_target) for host in ["x86_64", "aarch64"]],
    )
    return _with_locales(builder, locales).build()

linux_archive, _linux_archive_internal = _archive(
    "//native/hermes/package:linux_x86_64",
    "linux_x86_64",
)

darwin_archive, _darwin_archive_internal = _archive(
    "//native/hermes/package:darwin_arm64",
    "macos_aarch64",
)

darwin_x86_64_archive, _darwin_x86_64_archive_internal = _archive(
    "//native/hermes/package:darwin_x86_64",
    "macos_x86_64",
)

android_archive, _android_archive_internal = _android_archive(
    "//native/hermes/package:android_arm64",
)

android_armeabi_v7a_archive, _android_armeabi_v7a_archive_internal = _android_archive(
    "//native/hermes/package:android_armeabi_v7a",
)

android_x86_archive, _android_x86_archive_internal = _android_archive(
    "//native/hermes/package:android_x86",
)

android_x86_64_archive, _android_x86_64_archive_internal = _android_archive(
    "//native/hermes/package:android_x86_64",
)

ios_arm64_archive, _ios_arm64_archive_internal = _ios_archive(
    "//native/hermes/package:ios_arm64",
    "ios_arm64",
)

ios_sim_arm64_archive, _ios_sim_arm64_archive_internal = _ios_archive(
    "//native/hermes/package:ios_sim_arm64",
    "ios_sim_arm64",
)

ios_sim_x86_64_archive, _ios_sim_x86_64_archive_internal = _ios_archive(
    "//native/hermes/package:ios_sim_x86_64",
    "ios_sim_x86_64",
)

linux_all_locales_archive, _linux_all_locales_archive_internal = _archive(
    "//native/hermes/package:linux_x86_64",
    "linux_x86_64",
    locales = _ALL_LOCALES,
)

darwin_all_locales_archive, _darwin_all_locales_archive_internal = _archive(
    "//native/hermes/package:darwin_arm64",
    "macos_aarch64",
    locales = _ALL_LOCALES,
)

darwin_x86_64_all_locales_archive, _darwin_x86_64_all_locales_archive_internal = _archive(
    "//native/hermes/package:darwin_x86_64",
    "macos_x86_64",
    locales = _ALL_LOCALES,
)

android_all_locales_archive, _android_all_locales_archive_internal = _android_archive(
    "//native/hermes/package:android_arm64",
    locales = _ALL_LOCALES,
)

android_armeabi_v7a_all_locales_archive, _android_armeabi_v7a_all_locales_archive_internal = _android_archive(
    "//native/hermes/package:android_armeabi_v7a",
    locales = _ALL_LOCALES,
)

android_x86_all_locales_archive, _android_x86_all_locales_archive_internal = _android_archive(
    "//native/hermes/package:android_x86",
    locales = _ALL_LOCALES,
)

android_x86_64_all_locales_archive, _android_x86_64_all_locales_archive_internal = _android_archive(
    "//native/hermes/package:android_x86_64",
    locales = _ALL_LOCALES,
)

ios_arm64_all_locales_archive, _ios_arm64_all_locales_archive_internal = _ios_archive(
    "//native/hermes/package:ios_arm64",
    "ios_arm64",
    locales = _ALL_LOCALES,
)

ios_sim_arm64_all_locales_archive, _ios_sim_arm64_all_locales_archive_internal = _ios_archive(
    "//native/hermes/package:ios_sim_arm64",
    "ios_sim_arm64",
    locales = _ALL_LOCALES,
)

ios_sim_x86_64_all_locales_archive, _ios_sim_x86_64_all_locales_archive_internal = _ios_archive(
    "//native/hermes/package:ios_sim_x86_64",
    "ios_sim_x86_64",
    locales = _ALL_LOCALES,
)
