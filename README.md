# ЛР2. Алгоритмы

Используемые структуры из [ЛР1](https://github.com/nekolover-study/programming-lab1) включены в каталог lab1. Для сборки достаточно одного репозитория. Основной язык по заданию Rust. Дополнительная версия на C++.

```bash
g++ -std=c++20 -O2 cpp/main.cpp -o tasks
cargo build --manifest-path rust/Cargo.toml --release
echo 'nst((u)av)t))f' | ./tasks brackets
./tasks --file set.txt --query "SETADD x"
./tasks --file set.txt --query "SET_AT x"
./tasks --file set.txt --query "SETDEL x"
printf '1 2 3\n2 3 4\n5 6\n3 4 5\n' | ./tasks sets
printf '3\n3 1\n2 2\n3 3\n' | ./tasks pyramid
echo '8 3 10 1 6 15 4 7 12' | ./tasks view
echo 10000 | ./tasks hash
echo 523456795 | ./tasks fold
echo '2 7 SET 1 10 SET 2 20 GET 1 GET 1 GET 2 SET 3 30 GET 2' | ./tasks lfu
```

Для Rust замените `./tasks` на `rust/target/release/lab2`. Консольные задачи предполагают корректный ввод по условию. В sets каждое множество занимает отдельную строку. В pyramid сначала число блоков, затем пары ширина и высота. В view перечисляются ключи в порядке вставки. В lfu сначала ёмкость и число запросов. SET для существующего ключа повышает частоту. При равенстве вытесняется самая давняя запись.

В measurements.txt первые шесть строк относятся к C++, следующие шесть к Rust. После названия метода указаны размер, время вставки, поиска и удаления в микросекундах.
