# ./contest_res.sh xxx a

# backup
if [ $# -lt 1 ]; then
	echo 問題番号を指定してください
	exit 1
fi
if [ $# -lt 2 ]; then
	echo リセット後のテンプレート[a:コンテスト用,p:なし]を指定してください
	exit 1
fi

TIME=$(TZ=UTC-9 date '+%Y%m%d-%H%M%S')
cp src/main.rs problem_done/$1_$TIME.rs

# AtCoderスタイル
if [ $2 = "a" ]; then
    cp template/abc_z.rs src/main.rs
# YukiCoderスタイル
elif [ $2 = "y" ]; then
    cp template/yuki_z.rs src/main.rs
# Plainスタイル
elif [ $2 = "p" ]; then
    cp template/plain.rs src/main.rs
fi
