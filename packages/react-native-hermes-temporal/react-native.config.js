// NativeFormatjsHermesTemporal is a pure C++ TurboModule. Android autolinking
// adds android/CMakeLists.txt to the app's native build and registers the
// module in its C++ module provider.
module.exports = {
  dependency: {
    platforms: {
      android: {
        cxxModuleCMakeListsModuleName: 'formatjs_hermes_temporal_rn',
        cxxModuleCMakeListsPath: 'CMakeLists.txt',
        cxxModuleHeaderName: 'NativeFormatjsHermesTemporal',
      },
    },
  },
}
