#include "../lab1/cpp/adt.hpp"
#include "hash.hpp"
#include <chrono>
#include <fstream>
#include <iostream>
#include <sstream>
#include <tuple>
using namespace std;
using Clock = chrono::steady_clock;
class Set {
  Chain h;

public:
  void add(const string &k) { h.put(k, 1); }
  bool has(const string &k) const { return h.get(k).has_value(); }
  void del(const string &k) { h.del(k); }
  auto keys() const { return h.keys(); }
};
void fileSet(string path, string query) {
  Set s;
  ifstream file(path);
  string k, op, extra;
  while (file >> k)
    s.add(k);
  file.close();
  istringstream in(query);
  if (!(in >> op >> k) || in >> extra)
    throw invalid_argument("operation key");
  if (op == "SET_AT") {
    cout << (s.has(k) ? "TRUE" : "FALSE");
    return;
  }
  if (op == "SETADD")
    s.add(k);
  else if (op == "SETDEL")
    s.del(k);
  else
    throw invalid_argument("operation");
  ofstream out(path);
  auto keys = s.keys();
  Array<string> a;
  for (auto &key : keys)
    a.push(key);
  for (size_t i = 0; i < a.size(); i++)
    out << a.at(i) << '\n';
  if (!out)
    throw runtime_error("write");
  cout << "OK";
}
void brackets() {
  string s;
  getline(cin, s);
  Stack<size_t> open;
  for (size_t i = 0; i < s.size(); ++i)
    if (s[i] == '(')
      open.push(i);
    else if (s[i] == ')') {
      if (open.size())
        open.pop();
      else
        s[i] = 0;
    }
  while (open.size())
    s[open.pop()] = 0;
  for (char c : s)
    if (c)
      cout << c;
}
void print(const vector<string> &a) {
  for (size_t i = 0; i < a.size(); ++i)
    cout << (i ? " " : "") << a[i];
}
void best() {
  Array<Set> sets;
  string row;
  while (getline(cin, row)) {
    Set s;
    istringstream in(row);
    unsigned long long x;
    while (in >> x)
      s.add(to_string(x));
    sets.push(std::move(s));
  }
  vector<string> ans;
  size_t l = 0, r = 1;
  for (size_t i = 0; i < sets.size(); ++i) {
    auto keys = sets.at(i).keys();
    for (size_t j = i + 1; j < sets.size(); ++j) {
      vector<string> common;
      for (auto &x : keys)
        if (sets.at(j).has(x))
          common.push_back(x);
      if (common.size() >= ans.size()) {
        ans = common;
        l = i;
        r = j;
      }
    }
  }
  print(sets.at(l).keys());
  cout << " | ";
  print(sets.at(r).keys());
  cout << " => ";
  print(ans);
  cout << " (" << ans.size() << ")";
}
void pyramid() {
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
void view() {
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
template <class H> void bench(string label, Array<string> &keys) {
  H h;
  auto t = Clock::now();
  auto lap = [&]() {
    auto now = Clock::now();
    auto v = chrono::duration_cast<chrono::microseconds>(now - t).count();
    t = now;
    return v;
  };
  for (size_t i = 0; i < keys.size(); ++i)
    h.put(keys.at(i), i);
  auto a = lap();
  for (size_t i = 0; i < keys.size(); ++i)
    if (h.get(keys.at(i)) != static_cast<long long>(i))
      throw logic_error("lost key");
  auto b = lap();
  for (size_t i = 0; i < keys.size(); ++i)
    if (!h.del(keys.at(i)))
      throw logic_error("erase");
  auto c = lap();
  cout << label << " " << keys.size() << " " << a << " " << b << " " << c
       << " us";
}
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
int main(int argc, char **argv) try {
  string mode = argc > 1 ? argv[1] : "";
  if (argc == 5 && mode == "--file" && string(argv[3]) == "--query")
    fileSet(argv[2], argv[4]);
  else if (mode == "brackets")
    brackets();
  else if (mode == "sets")
    best();
  else if (mode == "pyramid")
    pyramid();
  else if (mode == "view")
    view();
  else if (mode == "fold") {
    string k;
    cin >> k;
    Chain h;
    Array<string> a;
    a.push(k);
    h.put(a.at(0), fold(k));
    cout << fold(k) << " slot=" << fold(k) % 16
         << " value=" << h.get(k).value();
  } else if (mode == "hash") {
    int n = 0;
    cin >> n;
    Array<string> a;
    for (int i = 0; i < n; ++i)
      a.push("k" + to_string(i * 7919LL));
    bench<Chain>("Chain", a);
    cout << '\n';
    bench<Cuckoo>("Cuckoo", a);
  } else if (mode == "lfu") {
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
  } else
    throw invalid_argument("brackets sets pyramid view hash fold lfu");
  cout << endl;
} catch (const exception &e) {
  cerr << e.what() << endl;
  return 1;
}
