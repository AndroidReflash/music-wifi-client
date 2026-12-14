#include <alsa/asoundlib.h>
#include <stdarg.h>

static void silent_error_handler(
    const char *file,
    int line,
    const char *function,
    int err,
    const char *fmt,
    ...
)
{
    (void)file;
    (void)line;
    (void)function;
    (void)err;
    (void)fmt;
}

int musicwifi_silence_alsa_errors(void)
{
    return snd_lib_error_set_handler(silent_error_handler);
}
