import { createContext, useContext, useMemo, type ReactNode } from "react";
import { usePreferences } from "../../state/settings/store";
import { barTintFor, UNTINTED, type BarTintPart, type PlusTint } from "./barGlassRules";
import { plusMenuSpace, searchShade } from "../../lib/menuTint";
import { useProfileLook, useTheme } from "../ui";

type BarTintScope = "bar" | "untinted" | null;

const BarTintScopeContext = createContext<BarTintScope>(null);

export function UntintedBar({ children }: { children: ReactNode }) {
  return <BarTintScopeContext.Provider value="untinted">{children}</BarTintScopeContext.Provider>;
}

export function TintedBar({ children }: { children: ReactNode }) {
  return <BarTintScopeContext.Provider value="bar">{children}</BarTintScopeContext.Provider>;
}

export const useBarTintScope = () => useContext(BarTintScopeContext);

export function usePlusMenuSpace(incognito: boolean): string | null {
  const on = usePreferences((p) => p.tintsNewTabMenu);
  const look = useProfileLook();
  return plusMenuSpace(on, incognito, look.swatch);
}

export function useBarTint(part: BarTintPart, incognito: boolean, dark?: boolean): PlusTint {
  const look = useProfileLook();
  const theme = useTheme();
  const choice = usePreferences((p) => p.barTint);
  const scope = useBarTintScope();
  if (incognito || scope === "untinted") return UNTINTED;
  return barTintFor(choice, part, look.isNeutral, look.tint, dark ?? theme.dark);
}

export function useSearchShade(incognito: boolean, dark: boolean): string {
  const look = useProfileLook();
  const tinted = useBarTint("plus", incognito).glass !== null;
  const space = tinted ? look.tint : null;
  const shadeDark = incognito || dark;
  return useMemo(() => searchShade(space, shadeDark), [space, shadeDark]);
}
