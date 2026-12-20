#include "ardia/win/native_window.h"

#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/base_window.h"

namespace ardia_win {

HWND WindowOfNative(gfx::NativeWindow native) {
  if (!native || !native->GetHost()) {
    return nullptr;
  }
  return native->GetHost()->GetAcceleratedWidget();
}

HWND WindowOf(BrowserWindowInterface* browser) {
  ui::BaseWindow* window = browser->GetWindow();
  if (!window) {
    return nullptr;
  }
  return WindowOfNative(window->GetNativeWindow());
}

}
