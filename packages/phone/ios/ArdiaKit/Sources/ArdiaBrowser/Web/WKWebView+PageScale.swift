#if canImport(UIKit)
import Foundation
import UIKit
import WebKit

@MainActor extension WKWebView {
  private var supportsViewScale: Bool {
    responds(to: NSSelectorFromString("_viewScale")) && responds(to: NSSelectorFromString("_setViewScale:"))
  }

  var pageScale: CGFloat {
    get {
      guard supportsViewScale, let scale = value(forKey: "viewScale") as? NSNumber else { return pageZoom }
      return CGFloat(scale.doubleValue)
    }
    set {
      if supportsViewScale {
        setValue(newValue, forKey: "viewScale")
      } else {
        pageZoom = newValue
      }
    }
  }
}
#endif
