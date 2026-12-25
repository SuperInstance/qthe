/* Votes that know when they are settled: the C side of the Rust crate.
 * One file, C99, whole numbers only, no library. MIT licence.
 *
 * A cell is one byte: two upper bits say which way, six lower bits how much.
 * A voice is one of the four ways, in a byte of its own. */
#ifndef QTHE_H
#define QTHE_H
#include <stddef.h>
#include <stdint.h>

enum { QTHE_GROUND = 0, QTHE_ATTRACT = 1, QTHE_REPEL = 2, QTHE_ABSTAIN = 3 };

typedef struct {
    int64_t net;   /* for less against, among those who have spoken */
    int64_t doubt; /* how much weight has not spoken */
} qthe_vote;

/* One way through another. Nothing times anything is nothing. */
static inline int qthe_times(int a, int b) {
    a &= 3;
    b &= 3;
    if (a == QTHE_GROUND || b == QTHE_GROUND) return QTHE_GROUND;
    if (a == QTHE_ABSTAIN || b == QTHE_ABSTAIN) return QTHE_ABSTAIN;
    return a == b ? QTHE_ATTRACT : QTHE_REPEL;
}

static inline void qthe_add(qthe_vote *vote, uint8_t weight, int voice) {
    const int much = weight & 63;
    switch (qthe_times(weight >> 6, voice)) {
    case QTHE_ATTRACT: vote->net += much; break;
    case QTHE_REPEL: vote->net -= much; break;
    case QTHE_ABSTAIN: vote->doubt += much; break;
    default: break;
    }
}

static inline qthe_vote qthe_tally(const uint8_t *weights, const uint8_t *voices, size_t n) {
    qthe_vote vote = {0, 0};
    for (size_t i = 0; i < n; i++) qthe_add(&vote, weights[i], voices[i]);
    return vote;
}

/* The outcome if the missing voices cannot change it, or QTHE_ABSTAIN. */
static inline int qthe_verdict(qthe_vote vote) {
    if (vote.net > vote.doubt) return QTHE_ATTRACT;
    if (vote.net < -vote.doubt) return QTHE_REPEL;
    return vote.doubt == 0 ? QTHE_GROUND : QTHE_ABSTAIN;
}

#endif
