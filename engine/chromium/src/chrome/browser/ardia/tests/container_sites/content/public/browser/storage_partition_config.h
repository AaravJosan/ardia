#pragma once
#include <string>
namespace content {
class StoragePartitionConfig {
 public:
  explicit StoragePartitionConfig(std::string domain) : domain_(std::move(domain)) {}
  const std::string& partition_domain() const { return domain_; }
  bool operator==(const StoragePartitionConfig&) const = default;

 private:
  std::string domain_;
};
}
