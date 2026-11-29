import { createContext, useContext } from "react";
import { t, type Lang, type MessageKey } from "./index";

const LangContext = createContext<Lang>("en");

export const LangProvider = LangContext.Provider;

export function useLang(): Lang {
  return useContext(LangContext);
}

export function useT() {
  const lang = useLang();
  return (key: MessageKey, params?: Record<string, string | number>) => t(lang, key, params);
}