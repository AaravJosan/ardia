#ifndef ARDIA_WIN_NATIVE_WINDOW_H_
#define ARDIA_WIN_NATIVE_WINDOW_H_

#include <windows.h>

#include "ui/gfx/native_ui_types.h"

class BrowserWindowInterface;

namespace ardia_win {

HWND WindowOfNative(gfx::NativeWindow native);
HWND WindowOf(BrowserWindowInterface* browser);

}

#endif
