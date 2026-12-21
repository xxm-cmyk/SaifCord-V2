export const APP_CONFIG = {
  name: "SaifCord",
  version: "0.1.0-alpha",
  defaultLocale: "ar-SA",
  supportedLocales: ["ar-SA", "en-GB"],
} as const;

export type SupportedLocale = (typeof APP_CONFIG.supportedLocales)[number];
