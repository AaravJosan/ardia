#pragma once
#include <memory>
#include "base/memory/scoped_refptr.h"
#include "content/public/browser/browser_context.h"
#include "content/public/browser/navigation_controller.h"
#include "content/public/browser/site_instance.h"
namespace content {
class WebContents {
 public:
  struct CreateParams {
    CreateParams(BrowserContext* context, SiteInstance* site) : context(context), site(site) {}
    BrowserContext* context;
    SiteInstance* site;
  };
  static std::unique_ptr<WebContents> Create(const CreateParams& params) {
    return std::unique_ptr<WebContents>(new WebContents(params));
  }
  SiteInstance* GetSiteInstance() const { return site_.get(); }
  BrowserContext* GetBrowserContext() const { return context_; }
  NavigationController& GetController() { return controller_; }

 private:
  explicit WebContents(const CreateParams& params) : context_(params.context), site_(params.site) {}
  BrowserContext* context_;
  scoped_refptr<SiteInstance> site_;
  NavigationController controller_;
};
}
