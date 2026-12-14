#pragma once
#include <vector>
#include "ui/base/page_transition_types.h"
#include "url/gurl.h"
namespace content {
class NavigationController {
 public:
  struct LoadURLParams {
    explicit LoadURLParams(const GURL& url) : url(url) {}
    GURL url;
    ui::PageTransition transition_type = ui::PAGE_TRANSITION_LINK;
  };
  void LoadURLWithParams(const LoadURLParams& params) { loads.push_back(params); }
  std::vector<LoadURLParams> loads;
};
}
