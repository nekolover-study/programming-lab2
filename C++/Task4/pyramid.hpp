#pragma once
#include "../common/array.hpp"
#include <algorithm>
#include <iostream>
#include <string>
#include <stdexcept>

namespace task4 {
using namespace std;

inline void pyramid() {
  int n;
  if (!(cin >> n) || n < 1 || n > 100000)
    throw invalid_argument("n");
  Array<pair<int, int>> a;
  while (n--) {
    int w, h;
    if (!(cin >> w >> h) || w < 1 || h < 1)
      throw invalid_argument("block");
    a.push({w, h});
  }
  auto v = a.values();
  sort(v.rbegin(), v.rend());
  long long total = 0;
  int last = 0;
  for (auto [w, h] : v)
    if (last != w) {
      last = w;
      total += h;
    }
  cout << total;
}
} // namespace task4
