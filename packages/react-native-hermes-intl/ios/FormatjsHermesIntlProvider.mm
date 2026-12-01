#import "FormatjsHermesIntlProvider.h"

#import <ReactCommon/CallInvoker.h>
#import <ReactCommon/TurboModule.h>
#import "NativeFormatjsHermesIntl.h"

@implementation FormatjsHermesIntlProvider

- (std::shared_ptr<facebook::react::TurboModule>)getTurboModule:
    (const facebook::react::ObjCTurboModule::InitParams &)params
{
  return std::make_shared<facebook::react::NativeFormatjsHermesIntl>(
      params.jsInvoker);
}

@end
