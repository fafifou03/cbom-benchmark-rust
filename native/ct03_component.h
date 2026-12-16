#include <openssl/ssl.h>

static int component_check(void) {
    SSL_CTX* context = SSL_CTX_new(TLS_method());
    if (!context) return 0;
    SSL_CTX_free(context);
    return 1;
}
