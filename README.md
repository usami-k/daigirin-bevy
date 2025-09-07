# daigirin-bevy

[ゆめみ大技林 '25](https://yumemi-inc.booth.pm/items/7003494)
に書いた記事
[Rust Bevy によるクリエイティブコーディング](https://zenn.dev/usamik26/articles/bevy-creative-coding)
のサンプルコードです。

- Bevy のセットアップ
    - [bevy_hello](src/bin/bevy_hello.rs)
- Bevy における ECS パターンの実装
    - [bevy_ecs](src/bin/bevy_ecs.rs)
- Bevy のプラグイン
    - [bevy_plugin](src/bin/bevy_plugin)
- 図形の描画
    - [draw](src/bin/draw.rs)
- 図形のアニメーション
    - [draw_animation](src/bin/draw_animation.rs)

## 実行方法

各サンプルは `cargo run` の `--bin` オプションを使って実行します。

```shell
cargo run --bin bevy_hello
```
