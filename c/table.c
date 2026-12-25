/* Prints the same table as `cargo run --example table`. CI compares them. */
#include "qthe.h"
#include <inttypes.h>
#include <stdio.h>

static uint64_t s = 2026;
static unsigned roll(unsigned n) {
    s ^= s << 13;
    s ^= s >> 7;
    s ^= s << 17;
    return (unsigned)((s >> 20) % n);
}

int main(void) {
    uint8_t w[300], v[300];
    for (int c = 0; c < 256; c++)
        for (int t = 0; t < 4; t++) {
            qthe_vote vote = {0, 0};
            qthe_add(&vote, (uint8_t)c, t);
            printf("%d %d %" PRId64 " %" PRId64 "\n", c, t, vote.net, vote.doubt);
        }
    for (int row = 0; row < 3000; row++) {
        unsigned n = roll(300), open = 1 + roll(40);
        for (unsigned i = 0; i < n; i++) {
            w[i] = (uint8_t)roll(192);
            v[i] = (uint8_t)(roll(open) == 0 ? 3 : 1 + roll(2));
        }
        qthe_vote vote = qthe_tally(w, v, n);
        printf("%u %" PRId64 " %" PRId64 " %d\n", n, vote.net, vote.doubt, qthe_verdict(vote));
    }
    return 0;
}
