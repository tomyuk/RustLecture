/* 第1回 4.3 照合用：名前が隠れている間に、ポインタで外側の変数へ書き込む（図4）。
 * 期待する出力：
 *   10        ブロックに入る前の x
 *   20 10     内側の x と、*outer で読んだ外側の変数
 *   20 30     *outer = 30 の直後。内側の x は20のまま
 *   30        ブロックを出たあとの x
 */
#include <stdio.h>

int main(void) {
    int x = 10;
    int *outer = &x; /* 外側の変数（領域A）のアドレスを覚えておく */
    printf("%d\n", x);
    {
        int x = 20; /* ここから先、このブロックの x は内側の変数（領域B） */
        printf("%d %d\n", x, *outer);
        *outer = 30; /* 名前 x は隠れていても、Aへは書き込める */
        printf("%d %d\n", x, *outer);
    }
    printf("%d\n", x);
    return 0;
}
