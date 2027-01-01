#ifndef CW_CORE_H
#define CW_CORE_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Input strings are borrowed during the call. Free responses with cw_free. */
char *cw_request(const char *json);
void cw_free(char *response);
/* PCM is borrowed until the next cw_audio call on this thread or thread exit. */
const float *cw_audio(const char *json);
uint32_t cw_audio_len(void);
#ifdef __cplusplus
}
#endif
#endif
