#import "FormatjsHermesTemporalProvider.h"

#import <ReactCommon/CallInvoker.h>
#import <ReactCommon/TurboModule.h>
#import "NativeFormatjsHermesTemporal.h"

@implementation FormatjsHermesTemporalProvider

- (std::shared_ptr<facebook::react::TurboModule>)getTurboModule:
    (const facebook::react::ObjCTurboModule::InitParams &)params
{
  return std::make_shared<facebook::react::NativeFormatjsHermesTemporal>(
      params.jsInvoker);
}

@end
