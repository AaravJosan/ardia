import { useEffect } from "react";
import { AppState } from "react-native";
import { appIcon } from "../../platform/appIcon";
import { countUsage } from "../telemetry/telemetry";
import { showToast } from "../toasts/store";
import { APP_ICON_COPY, appIconPickerOffered, tintColorOf, type TintLook } from "../../lib/appIcons";
import { createAppIconStore } from "./appIconRules";
import { offerAppIconPage } from "./nav";
import { setPreference, usePreferences } from "./store";

const appIcons = createAppIconStore(appIcon, {
  changed: () => countUsage("app_icons_changed"),
  failed: () => {
    countUsage("app_icon_changes_failed");
    showToast({ title: APP_ICON_COPY.failed, icon: "warning", outcome: "error" });
  },
});

export const useAppIcon = appIcons.store;

export const refreshAppIcon = appIcons.load;

export const chooseAppIcon = (id: string) => void appIcons.choose(id);

export const useAppIconOffered = () => useAppIcon((s) => appIconPickerOffered(s.offered));

export const useDefaultAppIcon = () => useAppIcon((s) => s.defaultIcon);

export const setAppIconTintWithTheme = (on: boolean) => setPreference("appIconTintWithTheme", on);

offerAppIconPage(() => appIconPickerOffered(useAppIcon.getState().offered));

const THEME_PREFERENCES = ["colorChoice", "customTheme", "presetThemes", "schemeChoice", "appIconTintWithTheme"] as const;

let stopNoting: (() => void) | null = null;

export function noteAppIconThemeChoices() {
  stopNoting?.();
  stopNoting = usePreferences.subscribe((now, before) => {
    if (THEME_PREFERENCES.some((name) => now[name] !== before[name])) appIcons.noteThemeChosen();
  });
}

export function useAppIconFollowsTheme(look: TintLook, dark: boolean, swatches: readonly { key: string; swatch: string }[]) {
  const on = usePreferences((p) => p.appIconTintWithTheme);
  const color = tintColorOf(look, swatches);
  useEffect(() => {
    const follow = () => {
      if (AppState.currentState === "active") void appIcons.follow({ on, color, dark });
    };
    follow();
    const listener = AppState.addEventListener("change", (state) => state === "active" && follow());
    return () => listener.remove();
  }, [on, color, dark]);
}
