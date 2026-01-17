# test_run.sh aaa
if [ $# -lt 1 ]; then
	echo 入力のファイルを指定してください
	exit 1
fi

TIME=`date +"%H%M%S"`
cargo run < src/in/$1 > src/out/$1_$TIME.txt