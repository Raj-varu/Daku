#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

static std::int64_t transform(std::int64_t x) { return x * 3 + 1; }

int main(int argc, char** argv) {
    const std::string workload = argc > 1 ? argv[1] : "";
    std::int64_t checksum = 0;
    if (workload == "numeric") {
        for (std::int64_t i = 0; i < 50'000'000; ++i) checksum += i;
    } else if (workload == "calls") {
        for (std::int64_t i = 0; i < 10'000'000; ++i) checksum += transform(i);
    } else if (workload == "array") {
        std::vector<std::int64_t> values; values.reserve(1'000'000);
        for (std::int64_t i = 0; i < 1'000'000; ++i) values.push_back(i);
        for (const auto value : values) checksum += value;
    } else if (workload == "object") {
        struct Item { std::int64_t x; std::int64_t y; } item{0, 7};
        for (std::int64_t i = 0; i < 5'000'000; ++i) { item.x = i; checksum += item.x + item.y; }
    } else if (workload == "hof") {
        std::vector<std::int64_t> values;
        for (std::int64_t i = 0; i < 500'000; ++i) values.push_back(i);
        std::vector<std::int64_t> mapped;
        for (const auto value : values) mapped.push_back(value * 2);
        std::vector<std::int64_t> filtered;
        for (const auto value : mapped) if (value > 500'000) filtered.push_back(value);
        for (const auto value : filtered) checksum += value;
    } else if (workload == "startup") {
        std::cout << "READY\n"; return 0;
    } else return 2;
    std::cout << "RESULT|" << workload << "|" << checksum << '\n';
}
