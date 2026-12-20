#include <stdio.h>
#include "engine.c"
int main(void){size(640,640);boot(0,0);typeMode=COVER;typeTime=3.2f;now=3.2f;advance(.1f);fwrite(page,4,W*H,stdout);}
