import { APP_CONFIG, type SupportedLocale } from "../core/app-config.js";
import { arSA } from "./locales/ar-SA.js";
import { enGB } from "./locales/en-GB.js";
import type { LocaleDefinition } from "./types.js";

export { APP_CONFIG };
export type { SupportedLocale } from "../core/app-config.js";
export type { LocaleDefinition } from "./types.js";

export const LOCALES: Record<SupportedLocale, LocaleDefinition> = {
  "ar-SA": arSA,
  "en-GB": enGB,
};

export function getLocale(locale: SupportedLocale = APP_CONFIG.defaultLocale): LocaleDefinition {
  return LOCALES[locale];
}

/**
 * Applies language and writing direction together to avoid mixed UI state.
 * Pass a root element in tests or embedded documents; defaults to the main document.
 */
export function setLocale(
  locale: SupportedLocale,
  root: HTMLElement = document.documentElement,
): LocaleDefinition {
  const definition = getLocale(locale);

  root.lang = definition.code;
  root.dir = definition.direction;
  root.dataset.locale = definition.code;

  return definition;
}
