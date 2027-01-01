#include "CWCore.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    char *result = cw_request("{\"op\":\"encode\",\"text\":\"K0EDL\"}");
    assert(strcmp(result, "\"-.- ----- . -.. .-..\"") == 0);
    cw_free(result);
    result = cw_request("{\"op\":\"valid\",\"call\":\"VK3ALT/P\"}");
    assert(strcmp(result, "true") == 0);
    cw_free(result);
    result = cw_request("broken json");
    assert(strstr(result, "\"error\"") != NULL);
    cw_free(result);

    const float *samples = cw_audio("{\"op\":\"audio\",\"text\":\"T\",\"wpm\":20,\"effective\":20,\"rate\":24000}");
    uint32_t count = cw_audio_len();
    assert(count >= 4320);
    double energy = 0;
    for (uint32_t i = 0; i < count; ++i) {
        assert(isfinite(samples[i]));
        energy += samples[i] * samples[i];
    }
    assert(energy > 1);
    puts("C interface passed");
    return 0;
}
