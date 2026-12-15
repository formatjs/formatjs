import {defineMessages, type IntlShape} from 'react-intl'

export interface NavItem {
  title: string
  path: string
  order?: number
}

export interface NavSection {
  title: string
  items: NavItem[]
  order?: number
}

const navMessages = defineMessages({
  sectionGettingStarted: {
    id: '2FdATtgx16',
    defaultMessage: 'Getting Started',
    description:
      'Sidebar navigation section heading for getting started guides',
  },
  itemInstallation: {
    id: 'N6YYnE7Og1',
    defaultMessage: 'Installation',
    description: 'Sidebar navigation item for the installation guide',
  },
  itemMessageDeclaration: {
    id: 'qT4mC8REQ7',
    defaultMessage: 'Message Declaration',
    description: 'Sidebar navigation item for the message declaration guide',
  },
  itemMessageExtraction: {
    id: 'UxPYAmAwog',
    defaultMessage: 'Message Extraction',
    description: 'Sidebar navigation item for the message extraction guide',
  },
  itemMessageDistribution: {
    id: '3aTEijSN+W',
    defaultMessage: 'Message Distribution',
    description: 'Sidebar navigation item for the message distribution guide',
  },
  itemApplicationWorkflow: {
    id: 'yFc96JpQmV',
    defaultMessage: 'Application Workflow',
    description: 'Sidebar navigation item for the application workflow guide',
  },
  sectionCoreConcepts: {
    id: 'NIioDTZ7Qj',
    defaultMessage: 'Core Concepts',
    description:
      'Sidebar navigation section heading for core internationalization concepts',
  },
  itemBasicI18nPrinciples: {
    id: 'ZBJ+NUHPh1',
    defaultMessage: 'Basic Internationalization Principles',
    description:
      'Sidebar navigation item for basic internationalization principles',
  },
  itemIcuSyntax: {
    id: 'xr9kJ2olHj',
    defaultMessage: 'ICU Message Syntax',
    description:
      'Sidebar navigation item for the ICU Message syntax documentation',
  },
  sectionReactIntl: {
    id: 'hwnOcCdPpA',
    defaultMessage: 'React Intl',
    description:
      'Sidebar navigation section heading for React Intl documentation; React Intl is a library name',
  },
  itemReactIntlOverview: {
    id: 'C4e1/VIu/g',
    defaultMessage: 'Overview',
    description: 'Sidebar navigation item for the React Intl overview page',
  },
  itemReactIntlApi: {
    id: 'IOpn696/1L',
    defaultMessage: 'API',
    description: 'Sidebar navigation item for the React Intl API reference',
  },
  itemReactIntlComponents: {
    id: 'lfSSDLtWQ6',
    defaultMessage: 'Components',
    description:
      'Sidebar navigation item for the React Intl components reference',
  },
  itemUpgrade2x: {
    id: 'vHdediTkDC',
    defaultMessage: 'Upgrade Guide 2.x',
    description: 'Sidebar navigation item for the React Intl 2.x upgrade guide',
  },
  itemUpgrade3x: {
    id: 'HEIYip4Tha',
    defaultMessage: 'Upgrade Guide 3.x',
    description: 'Sidebar navigation item for the React Intl 3.x upgrade guide',
  },
  itemUpgrade4x: {
    id: 'pl/ZdDmQ73',
    defaultMessage: 'Upgrade Guide 4.x',
    description: 'Sidebar navigation item for the React Intl 4.x upgrade guide',
  },
  itemUpgrade5x: {
    id: 'lh05MVwdck',
    defaultMessage: 'Upgrade Guide 5.x',
    description: 'Sidebar navigation item for the React Intl 5.x upgrade guide',
  },
  itemUpgrade6x: {
    id: 'koyoQuTFA6',
    defaultMessage: 'Upgrade Guide 6.x',
    description: 'Sidebar navigation item for the React Intl 6.x upgrade guide',
  },
  itemUpgrade7x: {
    id: 'O682jgTP5/',
    defaultMessage: 'Upgrade Guide 7.x',
    description: 'Sidebar navigation item for the React Intl 7.x upgrade guide',
  },
  itemUpgrade8x: {
    id: 'g6YBO+THox',
    defaultMessage: 'Upgrade Guide 8.x',
    description: 'Sidebar navigation item for the React Intl 8.x upgrade guide',
  },
  itemUpgrade10x: {
    id: 'tEc6K4PglE',
    defaultMessage: 'Upgrade Guide 10.x',
    description:
      'Sidebar navigation item for the React Intl 10.x upgrade guide',
  },
  itemUpgrade12x: {
    id: 'PG2LJUE1ya',
    defaultMessage: 'Upgrade Guide 12.x',
    description:
      'Sidebar navigation item for the React Intl 12.x upgrade guide',
  },
  sectionPolyfills: {
    id: 'nBWMCcOg7O',
    defaultMessage: 'Polyfills',
    description:
      'Sidebar navigation section heading for ECMA-402 Intl and Temporal polyfills',
  },
  itemPolyfillsOverview: {
    id: '7ojUgVi2Dy',
    defaultMessage: 'Overview',
    description: 'Sidebar navigation item for the polyfills overview page',
  },
  itemPolyfillsTemporal: {
    id: 'VDdO91gqv+',
    defaultMessage: 'Temporal',
    description:
      'Sidebar navigation item for the Temporal polyfill; Temporal is a JavaScript API name',
  },
  itemIntlCollator: {
    id: 'XUFcGC51gp',
    defaultMessage: 'Intl.Collator',
    description:
      'Sidebar navigation item for the Intl.Collator polyfill; Intl.Collator is a JavaScript API name',
  },
  itemIntlDateTimeFormat: {
    id: 'ZBA4Et51Rj',
    defaultMessage: 'Intl.DateTimeFormat',
    description:
      'Sidebar navigation item for the Intl.DateTimeFormat polyfill; Intl.DateTimeFormat is a JavaScript API name',
  },
  itemIntlDisplayNames: {
    id: '4mc9PnSr3X',
    defaultMessage: 'Intl.DisplayNames',
    description:
      'Sidebar navigation item for the Intl.DisplayNames polyfill; Intl.DisplayNames is a JavaScript API name',
  },
  itemIntlDurationFormat: {
    id: 'WLXc9rLa2N',
    defaultMessage: 'Intl.DurationFormat',
    description:
      'Sidebar navigation item for the Intl.DurationFormat polyfill; Intl.DurationFormat is a JavaScript API name',
  },
  itemIntlGetCanonicalLocales: {
    id: 'XaN4nk7YLn',
    defaultMessage: 'Intl.GetCanonicalLocales',
    description:
      'Sidebar navigation item for the Intl.GetCanonicalLocales polyfill; Intl.GetCanonicalLocales is a JavaScript API name',
  },
  itemIntlListFormat: {
    id: 'roX6ygTsis',
    defaultMessage: 'Intl.ListFormat',
    description:
      'Sidebar navigation item for the Intl.ListFormat polyfill; Intl.ListFormat is a JavaScript API name',
  },
  itemIntlLocale: {
    id: 'tUKwriZdYQ',
    defaultMessage: 'Intl.Locale',
    description:
      'Sidebar navigation item for the Intl.Locale polyfill; Intl.Locale is a JavaScript API name',
  },
  itemIntlLocaleMatcher: {
    id: 'ojkr3tMoCA',
    defaultMessage: 'Intl.LocaleMatcher',
    description:
      'Sidebar navigation item for the Intl.LocaleMatcher polyfill; Intl.LocaleMatcher is a JavaScript API name',
  },
  itemIntlNumberFormat: {
    id: 'MlOgZFkWyG',
    defaultMessage: 'Intl.NumberFormat',
    description:
      'Sidebar navigation item for the Intl.NumberFormat polyfill; Intl.NumberFormat is a JavaScript API name',
  },
  itemIntlPluralRules: {
    id: 'CiYWmAGQFU',
    defaultMessage: 'Intl.PluralRules',
    description:
      'Sidebar navigation item for the Intl.PluralRules polyfill; Intl.PluralRules is a JavaScript API name',
  },
  itemIntlRelativeTimeFormat: {
    id: 'JxgGu/oQBB',
    defaultMessage: 'Intl.RelativeTimeFormat',
    description:
      'Sidebar navigation item for the Intl.RelativeTimeFormat polyfill; Intl.RelativeTimeFormat is a JavaScript API name',
  },
  itemIntlSegmenter: {
    id: 'qSgqPNK3Pm',
    defaultMessage: 'Intl.Segmenter',
    description:
      'Sidebar navigation item for the Intl.Segmenter polyfill; Intl.Segmenter is a JavaScript API name',
  },
  itemIntlSupportedValuesOf: {
    id: 'mNWW3CHD98',
    defaultMessage: 'Intl.supportedValuesOf',
    description:
      'Sidebar navigation item for the Intl.supportedValuesOf polyfill; Intl.supportedValuesOf is a JavaScript API name',
  },
  sectionRust: {
    id: '1rTZv/82Yp',
    defaultMessage: 'Rust',
    description:
      'Sidebar navigation section heading for Rust crates and runtimes; Rust is a programming language name',
  },
  itemRustOverview: {
    id: 'XOGqRdtRz7',
    defaultMessage: 'Overview',
    description: 'Sidebar navigation item for the Rust crates overview page',
  },
  itemRustTemporal: {
    id: 'jJv587r7Qh',
    defaultMessage: 'Temporal',
    description:
      'Sidebar navigation item for the Rust Temporal crate; Temporal is an API name',
  },
  itemRustIntlRuntime: {
    id: 'Cf9FQJGB2u',
    defaultMessage: 'Intl Runtime',
    description:
      'Sidebar navigation item for the Rust Intl Runtime documentation',
  },
  itemRustIcuMessageFormat: {
    id: 'VkiwsVioJ2',
    defaultMessage: 'ICU MessageFormat',
    description: 'Sidebar navigation item for the Rust ICU MessageFormat crate',
  },
  itemRustLinter: {
    id: 'QREy98wMSb',
    defaultMessage: 'Linter',
    description: 'Sidebar navigation item for the Rust Linter crate',
  },
  itemRustJavaPrintfParser: {
    id: 'oP67yv0FjR',
    defaultMessage: 'Java Printf Parser',
    description:
      'Sidebar navigation item for the Rust Java Printf Parser crate',
  },
  itemRustApplePrintfParser: {
    id: 'dcKazh+Vj1',
    defaultMessage: 'Apple Printf Parser',
    description:
      'Sidebar navigation item for the Rust Apple Printf Parser crate',
  },
  itemRustIcuMessageFormatParser: {
    id: 'd2ctUC9Flu',
    defaultMessage: 'ICU MessageFormat Parser',
    description:
      'Sidebar navigation item for the Rust ICU MessageFormat Parser crate',
  },
  itemRustIcuSkeletonParser: {
    id: 'jC423brGNL',
    defaultMessage: 'ICU Skeleton Parser',
    description:
      'Sidebar navigation item for the Rust ICU Skeleton Parser crate',
  },
  sectionPython: {
    id: 'OjWGuSP7HM',
    defaultMessage: 'Python',
    description:
      'Sidebar navigation section heading for Python packages; Python is a programming language name',
  },
  itemPythonOverview: {
    id: 'vp/dk0ke5d',
    defaultMessage: 'Overview',
    description:
      'Sidebar navigation item for the Python packages overview page',
  },
  sectionTooling: {
    id: '74aY0Df+aQ',
    defaultMessage: 'Tooling',
    description:
      'Sidebar navigation section heading for FormatJS CLI and bundler tooling',
  },
  itemToolingCli: {
    id: 't3HQHl47Nh',
    defaultMessage: 'CLI',
    description: 'Sidebar navigation item for the FormatJS CLI documentation',
  },
  itemToolingBazel: {
    id: 'H2oc4mPuRO',
    defaultMessage: 'Bazel',
    description:
      'Sidebar navigation item for the Bazel rules documentation; Bazel is a build tool name',
  },
  itemToolingBabelPlugin: {
    id: 'svLSsnjJX6',
    defaultMessage: 'Babel Plugin',
    description: 'Sidebar navigation item for the Babel plugin documentation',
  },
  itemToolingTsTransformer: {
    id: 'BxSacat8AA',
    defaultMessage: 'TypeScript Transformer',
    description:
      'Sidebar navigation item for the TypeScript transformer documentation',
  },
  itemToolingUnplugin: {
    id: 'yqLo4FzdEb',
    defaultMessage: 'Unplugin',
    description:
      'Sidebar navigation item for the Unplugin bundler integration documentation',
  },
  itemToolingSwcPlugin: {
    id: 't4eIkEqBb3',
    defaultMessage: 'SWC Plugin',
    description: 'Sidebar navigation item for the SWC plugin documentation',
  },
  itemToolingEslintPlugin: {
    id: 'hMXpyZEnKt',
    defaultMessage: 'ESLint Plugin',
    description: 'Sidebar navigation item for the ESLint plugin documentation',
  },
  sectionGuides: {
    id: 'svS/B2nBT8',
    defaultMessage: 'Guides',
    description: 'Sidebar navigation section heading for practical guides',
  },
  itemGuidesBestPractices: {
    id: 'yBN2TTt0Nc',
    defaultMessage: 'Best Practices',
    description: 'Sidebar navigation item for the i18n best practices guide',
  },
  itemGuidesTestingReactIntl: {
    id: 'XYmyejl3ja',
    defaultMessage: 'Testing with React Intl',
    description:
      'Sidebar navigation item for the testing with React Intl guide',
  },
  itemGuidesRuntimeRequirements: {
    id: 'yUZz++MMsc',
    defaultMessage: 'Runtime Requirements',
    description: 'Sidebar navigation item for the runtime requirements guide',
  },
  itemGuidesAdvancedUsage: {
    id: '/KWgD7HqBn',
    defaultMessage: 'Advanced Usage',
    description: 'Sidebar navigation item for the advanced usage guide',
  },
  itemGuidesWrapperComponents: {
    id: 'tcYdEA5v4m',
    defaultMessage: 'Wrapper Components with Auto ID',
    description:
      'Sidebar navigation item for the wrapper components with auto ID guide',
  },
  itemGuidesBundlerPlugins: {
    id: 'zcHh0nKNry',
    defaultMessage: 'Bundler Plugins',
    description: 'Sidebar navigation item for the bundler plugins guide',
  },
  itemGuidesNextjsAppRouter: {
    id: 'xiWpY1q8QT',
    defaultMessage: 'Next.js App Router + RSC',
    description:
      'Sidebar navigation item for the Next.js App Router and React Server Components guide',
  },
  itemGuidesReactNativeHermes: {
    id: 'N7Oit5Yd/8',
    defaultMessage: 'React Native + Hermes',
    description:
      'Sidebar navigation item for the React Native and Hermes guide',
  },
  itemGuidesHermesIntlSdk: {
    id: 'HU5dulEwx+',
    defaultMessage: 'Hermes Intl SDK',
    description: 'Sidebar navigation item for the Hermes Intl SDK guide',
  },
  itemGuidesMigrateI18next: {
    id: 'Lxsw1Lfq6t',
    defaultMessage: 'Migrate from i18next',
    description: 'Sidebar navigation item for the migration from i18next guide',
  },
  itemGuidesMigrateLingui: {
    id: 'Utjwh6denW',
    defaultMessage: 'Migrate from Lingui',
    description: 'Sidebar navigation item for the migration from Lingui guide',
  },
  itemGuidesPerformance: {
    id: 'zMKvBzmXPs',
    defaultMessage: 'Performance Tuning',
    description: 'Sidebar navigation item for the performance tuning guide',
  },
  itemGuidesDistributeLibraries: {
    id: 'b8PDU6DftY',
    defaultMessage: 'Distribute Libraries',
    description: 'Sidebar navigation item for the distribute libraries guide',
  },
  itemGuidesDevelopment: {
    id: 'IhWYuZdvi7',
    defaultMessage: 'Development',
    description:
      'Sidebar navigation item for the contributor development guide',
  },
  sectionSkills: {
    id: 'rxSpdm5HtF',
    defaultMessage: 'Skills',
    description:
      'Sidebar navigation section heading for AI agent skills documentation',
  },
  itemSkillsOverview: {
    id: 'V1DgTwWWMw',
    defaultMessage: 'Overview',
    description: 'Sidebar navigation item for the agent skills overview page',
  },
  itemSkillsLocalizationReview: {
    id: 'MxDKiw/xrB',
    defaultMessage: 'Localization Review',
    description:
      'Sidebar navigation item for the localization review skill documentation',
  },
  itemSkillsTranslate: {
    id: 'ieQYLrRNpw',
    defaultMessage: 'Translate',
    description:
      'Sidebar navigation item for the translate skill documentation',
  },
  sectionOtherApis: {
    id: 'U2qtCIIij6',
    defaultMessage: 'Other APIs',
    description:
      'Sidebar navigation section heading for other FormatJS packages and framework integrations',
  },
  itemOtherFormatjsIntl: {
    id: 'xAmkHm8FWb',
    defaultMessage: '@formatjs/intl',
    description:
      'Sidebar navigation item for the @formatjs/intl package; @formatjs/intl is an npm package name',
  },
  itemOtherSvelteIntl: {
    id: 'W52WSGxZxo',
    defaultMessage: '@formatjs/svelte-intl',
    description:
      'Sidebar navigation item for the @formatjs/svelte-intl package; @formatjs/svelte-intl is an npm package name',
  },
  itemOtherEmberIntl: {
    id: '1Zy7OXQvIU',
    defaultMessage: 'ember-intl',
    description:
      'Sidebar navigation item for the ember-intl package; ember-intl is an npm package name',
  },
  itemOtherVueIntl: {
    id: '64B47ZEOzU',
    defaultMessage: 'Vue Intl',
    description:
      'Sidebar navigation item for the Vue Intl package; Vue Intl is a library name',
  },
  itemOtherIntlMessageFormat: {
    id: 'j5hWJBlZrp',
    defaultMessage: 'Intl MessageFormat',
    description: 'Sidebar navigation item for the Intl MessageFormat package',
  },
  itemOtherIcuMessageFormatParser: {
    id: 'Z4BKTuHaBm',
    defaultMessage: 'ICU MessageFormat Parser',
    description:
      'Sidebar navigation item for the ICU MessageFormat Parser package',
  },
})

// Hardcoded navigation tree - can be generated from file system later
export function getNavigationTree(intl: IntlShape): NavSection[] {
  return [
    {
      title: intl.formatMessage(navMessages.sectionGettingStarted),
      order: 1,
      items: [
        {
          title: intl.formatMessage(navMessages.itemInstallation),
          path: 'getting-started/installation',
        },
        {
          title: intl.formatMessage(navMessages.itemMessageDeclaration),
          path: 'getting-started/message-declaration',
        },
        {
          title: intl.formatMessage(navMessages.itemMessageExtraction),
          path: 'getting-started/message-extraction',
        },
        {
          title: intl.formatMessage(navMessages.itemMessageDistribution),
          path: 'getting-started/message-distribution',
        },
        {
          title: intl.formatMessage(navMessages.itemApplicationWorkflow),
          path: 'getting-started/application-workflow',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionCoreConcepts),
      order: 2,
      items: [
        {
          title: intl.formatMessage(navMessages.itemBasicI18nPrinciples),
          path: 'core-concepts/basic-internationalization-principles',
        },
        {
          title: intl.formatMessage(navMessages.itemIcuSyntax),
          path: 'core-concepts/icu-syntax',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionReactIntl),
      order: 3,
      items: [
        {
          title: intl.formatMessage(navMessages.itemReactIntlOverview),
          path: 'react-intl',
        },
        {
          title: intl.formatMessage(navMessages.itemReactIntlApi),
          path: 'react-intl/api',
        },
        {
          title: intl.formatMessage(navMessages.itemReactIntlComponents),
          path: 'react-intl/components',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade2x),
          path: 'react-intl/upgrade-guide-2.x',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade3x),
          path: 'react-intl/upgrade-guide-3.x',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade4x),
          path: 'react-intl/upgrade-guide-4.x',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade5x),
          path: 'react-intl/upgrade-guide-5.x',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade6x),
          path: 'react-intl/upgrade-guide-6.x',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade7x),
          path: 'react-intl/upgrade-guide-7.x',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade8x),
          path: 'react-intl/upgrade-guide-8.x',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade10x),
          path: 'react-intl/upgrade-guide-10.x',
        },
        {
          title: intl.formatMessage(navMessages.itemUpgrade12x),
          path: 'react-intl/upgrade-guide-12.x',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionPolyfills),
      order: 4,
      items: [
        {
          title: intl.formatMessage(navMessages.itemPolyfillsOverview),
          path: 'polyfills',
        },
        {
          title: intl.formatMessage(navMessages.itemPolyfillsTemporal),
          path: 'polyfills/temporal',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlCollator),
          path: 'polyfills/intl-collator',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlDateTimeFormat),
          path: 'polyfills/intl-datetimeformat',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlDisplayNames),
          path: 'polyfills/intl-displaynames',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlDurationFormat),
          path: 'polyfills/intl-durationformat',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlGetCanonicalLocales),
          path: 'polyfills/intl-getcanonicallocales',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlListFormat),
          path: 'polyfills/intl-listformat',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlLocale),
          path: 'polyfills/intl-locale',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlLocaleMatcher),
          path: 'polyfills/intl-localematcher',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlNumberFormat),
          path: 'polyfills/intl-numberformat',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlPluralRules),
          path: 'polyfills/intl-pluralrules',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlRelativeTimeFormat),
          path: 'polyfills/intl-relativetimeformat',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlSegmenter),
          path: 'polyfills/intl-segmenter',
        },
        {
          title: intl.formatMessage(navMessages.itemIntlSupportedValuesOf),
          path: 'polyfills/intl-supportedvaluesof',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionRust),
      order: 5,
      items: [
        {
          title: intl.formatMessage(navMessages.itemRustOverview),
          path: 'rust',
        },
        {
          title: intl.formatMessage(navMessages.itemRustTemporal),
          path: 'rust/temporal',
        },
        {
          title: intl.formatMessage(navMessages.itemRustIntlRuntime),
          path: 'rust/intl',
        },
        {
          title: intl.formatMessage(navMessages.itemRustIcuMessageFormat),
          path: 'rust/icu-messageformat',
        },
        {
          title: intl.formatMessage(navMessages.itemRustLinter),
          path: 'rust/linter',
        },
        {
          title: intl.formatMessage(navMessages.itemRustJavaPrintfParser),
          path: 'tooling/rust-java-printf-parser',
        },
        {
          title: intl.formatMessage(navMessages.itemRustApplePrintfParser),
          path: 'tooling/rust-apple-printf-parser',
        },
        {
          title: intl.formatMessage(navMessages.itemRustIcuMessageFormatParser),
          path: 'tooling/rust-icu-messageformat-parser',
        },
        {
          title: intl.formatMessage(navMessages.itemRustIcuSkeletonParser),
          path: 'tooling/rust-icu-skeleton-parser',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionPython),
      order: 6,
      items: [
        {
          title: intl.formatMessage(navMessages.itemPythonOverview),
          path: 'python',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionTooling),
      order: 7,
      items: [
        {
          title: intl.formatMessage(navMessages.itemToolingCli),
          path: 'tooling/cli',
        },
        {
          title: intl.formatMessage(navMessages.itemToolingBazel),
          path: 'tooling/bazel',
        },
        {
          title: intl.formatMessage(navMessages.itemToolingBabelPlugin),
          path: 'tooling/babel-plugin',
        },
        {
          title: intl.formatMessage(navMessages.itemToolingTsTransformer),
          path: 'tooling/ts-transformer',
        },
        {
          title: intl.formatMessage(navMessages.itemToolingUnplugin),
          path: 'tooling/unplugin',
        },
        {
          title: intl.formatMessage(navMessages.itemToolingSwcPlugin),
          path: 'tooling/swc-plugin',
        },
        {
          title: intl.formatMessage(navMessages.itemToolingEslintPlugin),
          path: 'tooling/linter',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionGuides),
      order: 8,
      items: [
        {
          title: intl.formatMessage(navMessages.itemGuidesBestPractices),
          path: 'guides/best-practices',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesTestingReactIntl),
          path: 'guides/testing-with-react-intl',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesRuntimeRequirements),
          path: 'guides/runtime-requirements',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesAdvancedUsage),
          path: 'guides/advanced-usage',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesWrapperComponents),
          path: 'guides/wrapper-components',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesBundlerPlugins),
          path: 'guides/bundler-plugins',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesNextjsAppRouter),
          path: 'guides/nextjs-app-router',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesReactNativeHermes),
          path: 'guides/react-native-hermes',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesHermesIntlSdk),
          path: 'guides/hermes-intl',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesMigrateI18next),
          path: 'guides/migrate-from-i18next',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesMigrateLingui),
          path: 'guides/migrate-from-lingui',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesPerformance),
          path: 'guides/performance',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesDistributeLibraries),
          path: 'guides/distribute-libraries',
        },
        {
          title: intl.formatMessage(navMessages.itemGuidesDevelopment),
          path: 'guides/develop',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionSkills),
      order: 9,
      items: [
        {
          title: intl.formatMessage(navMessages.itemSkillsOverview),
          path: 'skills',
        },
        {
          title: intl.formatMessage(navMessages.itemSkillsLocalizationReview),
          path: 'skills/localization-review',
        },
        {
          title: intl.formatMessage(navMessages.itemSkillsTranslate),
          path: 'skills/translate',
        },
      ],
    },
    {
      title: intl.formatMessage(navMessages.sectionOtherApis),
      order: 10,
      items: [
        {
          title: intl.formatMessage(navMessages.itemOtherFormatjsIntl),
          path: 'intl',
        },
        {
          title: intl.formatMessage(navMessages.itemOtherSvelteIntl),
          path: 'svelte-intl',
        },
        {
          title: intl.formatMessage(navMessages.itemOtherEmberIntl),
          path: 'ember-intl',
        },
        {
          title: intl.formatMessage(navMessages.itemOtherVueIntl),
          path: 'vue-intl',
        },
        {
          title: intl.formatMessage(navMessages.itemOtherIntlMessageFormat),
          path: 'intl-messageformat',
        },
        {
          title: intl.formatMessage(
            navMessages.itemOtherIcuMessageFormatParser
          ),
          path: 'icu-messageformat-parser',
        },
      ],
    },
  ]
}
