export type TextDirection = "rtl" | "ltr";

export interface LocaleDictionary {
  app: {
    name: string;
    tagline: string;
  };
  common: {
    loading: string;
    save: string;
    cancel: string;
    settings: string;
    language: string;
  };
  navigation: {
    home: string;
    plugins: string;
    updates: string;
  };
}

export interface LocaleDefinition {
  code: "ar-SA" | "en-GB";
  direction: TextDirection;
  messages: LocaleDictionary;
}
