#pragma once
#include "../common/array.hpp"
#include <optional>
#include <tuple>
#include <iostream>
#include <string>
#include <stdexcept>

namespace task7 {
using namespace std;

class Lfu {
  struct Item {
    long long key = 0, value = 0;
    int freq = 1, time = 0;
  };
  size_t cap;
  Array<Item> a;

public:
  explicit Lfu(size_t capacity) : cap(capacity) {}
  long long access(long long k, optional<long long> v, int t) {
    size_t victim = 0;
    for (size_t i = 0; i < a.size(); ++i) {
      auto &e = a.at(i);
      if (e.key == k) {
        if (v)
          e.value = *v;
        ++e.freq;
        e.time = t;
        return e.value;
      }
      auto &m = a.at(victim);
      if (tie(e.freq, e.time) < tie(m.freq, m.time))
        victim = i;
    }
    if (v && cap) {
      if (a.size() == cap)
        a.erase(victim);
      a.push({k, *v, 1, t});
    }
    return -1;
  }
};

inline void run() {
  size_t cap;
  int count;
  if (!(cin >> cap >> count))
    throw invalid_argument("capacity count");
  Lfu cache(cap);
  bool first = true;
  for (int t = 0; t < count; ++t) {
    string op;
    long long k, v;
    if (!(cin >> op >> k))
      throw invalid_argument("request");
    if (op == "SET" && cin >> v)
      cache.access(k, v, t);
    else if (op == "GET") {
      cout << (first ? "" : " ") << cache.access(k, nullopt, t);
      first = false;
    } else
      throw invalid_argument("GET or SET");
  }
}
} // namespace task7
