#pragma once
#include "../common/stack.hpp"
#include "../common/array.hpp"
#include <iostream>
#include <string>
#include <stdexcept>

namespace task5 {
using namespace std;

inline void view() {
  struct Node {
    long long x;
    int child[2] = {-1, -1};
  };
  Array<Node> tree;
  long long x;
  int root = -1;
  while (cin >> x) {
    int *edge = &root;
    while (*edge != -1) {
      auto &n = tree.at(*edge);
      if (n.x == x)
        break;
      edge = &n.child[x > n.x];
    }
    if (*edge == -1) {
      *edge = static_cast<int>(tree.size());
      tree.push({x});
    }
  }
  Stack<pair<int, int>> st;
  if (root != -1)
    st.push({root, 0});
  int levels = 0;
  while (st.size()) {
    auto [i, level] = st.pop();
    auto &n = tree.at(i);
    if (level == levels) {
      cout << (level ? " " : "") << n.x;
      ++levels;
    }
    for (int p : n.child)
      if (p != -1)
        st.push({p, level + 1});
  }
}
} // namespace task5
