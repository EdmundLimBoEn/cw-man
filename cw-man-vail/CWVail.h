#ifndef CW_VAIL_H
#define CW_VAIL_H
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* One handle per stream, used by one thread at a time. NULL on allocation failure. */
typedef struct CWVail CWVail;
CWVail *cw_vail_new(void);
/* Fill exactly 85 mono signed samples at 8 kHz, then feed. Zero-pad a partial last frame. */
int16_t *cw_vail_input(CWVail *);
void cw_vail_feed(CWVail *);
void cw_vail_finish(CWVail *);  /* once at EOF, before reading the final result */
/* Current station's rolling text including revisions. Borrowed until the next call. */
const char *cw_vail_text(CWVail *);
int cw_vail_wpm(CWVail *);      /* -1 if unknown */
int cw_vail_pitch(CWVail *);    /* Hz, -1 if unknown */
void cw_vail_free(CWVail *);

#ifdef __cplusplus
}
#endif
#endif
