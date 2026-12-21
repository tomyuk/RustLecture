/* 第1回 4.3 照合用：代入とシャドーイングを比べる。
 * 各行に「ブロックに入る前・ブロックの中・ブロックを出たあと」の x を表示する。
 * 期待する出力：
 *   10 20 20
 *   10 20 10
 *   10 21 10
 */
#include <stdio.h>

/* 代入のみ：外側の x（領域A）に20を書き込む */
static void assignment_only(void) {
    int x = 10;
    int before = x, inside;
    {
        x = 20;
        inside = x;
    }
    printf("%d %d %d\n", before, inside, x);
}

/* シャドーイングのみ：内側で同名の x（領域B）を宣言する */
static void shadowing_only(void) {
    int x = 10;
    int before = x, inside;
    {
        int x = 20;
        inside = x;
    }
    printf("%d %d %d\n", before, inside, x);
}

/* 両方：内側の宣言でシャドーイングが起こり、次の代入でBの20が21になる */
static void both(void) {
    int x = 10;
    int before = x, inside;
    {
        int x = 20;
        x = x + 1;
        inside = x;
    }
    printf("%d %d %d\n", before, inside, x);
}

int main(void) {
    assignment_only();
    shadowing_only();
    both();
    return 0;
}
