#pragma once
#include <optional>
#include "base/memory/scoped_refptr.h"
#include "content/public/browser/browser_context.h"
#include "content/public/browser/storage_partition_config.h"
#include "url/gurl.h"
namespace content {
class SiteInstance {
 public:
  static bool ShouldAssignSiteForURL(const GURL& url) { return url.scheme() != "about" || !url.IsAboutBlank(); }
  static scoped_refptr<SiteInstance> CreateForFixedStoragePartition(BrowserContext* context, const GURL& url,
                                                                    const StoragePartitionConfig& config) {
    return scoped_refptr<SiteInstance>(new SiteInstance(context, url, config));
  }
  bool HasSite() const { return ShouldAssignSiteForURL(url_); }
  std::optional<StoragePartitionConfig> GetStoragePartitionConfig() const {
    if (!HasSite()) return std::nullopt;
    return config_;
  }
  BrowserContext* GetBrowserContext() const { return context_; }
  const GURL& created_for() const { return url_; }
  void AddRef() const { ++count_; }
  void Release() const {
    if (--count_ == 0) delete this;
  }

 private:
  SiteInstance(BrowserContext* context, const GURL& url, const StoragePartitionConfig& config)
      : context_(context), url_(url), config_(config) {}
  BrowserContext* context_;
  GURL url_;
  StoragePartitionConfig config_;
  mutable int count_ = 0;
};
}
