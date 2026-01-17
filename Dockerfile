# 最新のRust公式イメージを使用
FROM rust:latest

# デバッグに必要なツール（lldb）をインストール
RUN apt-get update && apt-get install -y lldb && rm -rf /var/lib/apt/lists/*

# コンテナ内の作業ディレクトリ
WORKDIR /workspace

# ソースコードをコピー
COPY . .

# 起動時にbashを使えるようにしておく
CMD ["bash"]