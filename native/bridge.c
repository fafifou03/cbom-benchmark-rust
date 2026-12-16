#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <openssl/evp.h>
#include <openssl/rand.h>
#include <openssl/err.h>
#include <openssl/provider.h>
#include <openssl/rsa.h>
#include <openssl/ec.h>
#include <openssl/ssl.h>
#include <oqs/oqs.h>

#define REQUIRE(x)                                                                    \
    do {                                                                              \
        if (!(x)) {                                                                   \
            fprintf(stderr, "Validation failed at %s line %d\n", __FILE__, __LINE__); \
            ERR_print_errors_fp(stderr);                                              \
            abort();                                                                  \
        }                                                                             \
    } while (0)
static const unsigned char message[] = "abc";
static const unsigned char altered[] = "abd";

static void start(void) {
    REQUIRE(OSSL_PROVIDER_load(NULL, "default"));
}

static int encapsulation(OQS_KEM* k) {
    REQUIRE(k);
    unsigned char* pk = (unsigned char*)OQS_MEM_malloc(k->length_public_key);
    unsigned char* sk = (unsigned char*)OQS_MEM_malloc(k->length_secret_key);
    unsigned char* ct = (unsigned char*)OQS_MEM_malloc(k->length_ciphertext);
    unsigned char* s = (unsigned char*)OQS_MEM_malloc(2 * k->length_shared_secret);
    REQUIRE(pk && sk && ct && s && k->length_shared_secret);
    REQUIRE(OQS_KEM_keypair(k, pk, sk) == OQS_SUCCESS);
    REQUIRE(OQS_KEM_encaps(k, ct, s, pk) == OQS_SUCCESS);
    REQUIRE(OQS_KEM_decaps(k, s + k->length_shared_secret, ct, sk) == OQS_SUCCESS);
    REQUIRE(!CRYPTO_memcmp(s, s + k->length_shared_secret, k->length_shared_secret));
    OQS_MEM_secure_free(sk, k->length_secret_key);
    OQS_MEM_secure_free(s, 2 * k->length_shared_secret);
    OQS_MEM_insecure_free(ct);
    OQS_MEM_insecure_free(pk);
    OQS_KEM_free(k);
    return 1;
}

static void advance(SSL* peer) {
    if (SSL_is_init_finished(peer)) return;
    int r = SSL_do_handshake(peer);
    if (r != 1) {
        int why = SSL_get_error(peer, r);
        REQUIRE(why == SSL_ERROR_WANT_READ || why == SSL_ERROR_WANT_WRITE);
    }
}
static int negotiate(const char* group) {
    SSL_CTX* ctx = SSL_CTX_new(TLS_method());
    REQUIRE(ctx && SSL_CTX_set_min_proto_version(ctx, TLS1_3_VERSION));
    REQUIRE(SSL_CTX_set_max_proto_version(ctx, TLS1_3_VERSION));
    REQUIRE(SSL_CTX_set_ciphersuites(ctx, "TLS_AES_128_GCM_SHA256"));
    REQUIRE(SSL_CTX_set1_groups_list(ctx, group));
    EVP_PKEY* key = EVP_PKEY_Q_keygen(NULL, NULL, "ED25519");
    X509* cert = X509_new();
    REQUIRE(key && cert && X509_set_version(cert, 2));
    REQUIRE(ASN1_INTEGER_set(X509_get_serialNumber(cert), 1));
    REQUIRE(X509_gmtime_adj(X509_getm_notBefore(cert), -60));
    REQUIRE(X509_gmtime_adj(X509_getm_notAfter(cert), 3600));
    X509_NAME* subject = X509_get_subject_name(cert);
    REQUIRE(X509_NAME_add_entry_by_txt(subject, "CN", MBSTRING_ASC,
                                       (const unsigned char*)"localhost", -1, -1, 0));
    REQUIRE(X509_set_issuer_name(cert, subject) && X509_set_pubkey(cert, key));
    REQUIRE(X509_sign(cert, key, NULL) > 0);
    REQUIRE(SSL_CTX_use_certificate(ctx, cert) && SSL_CTX_use_PrivateKey(ctx, key));
    REQUIRE(X509_STORE_add_cert(SSL_CTX_get_cert_store(ctx), cert));
    SSL *a = SSL_new(ctx), *b = SSL_new(ctx);
    BIO *x = NULL, *y = NULL;
    REQUIRE(a && b && BIO_new_bio_pair(&x, 0, &y, 0));
    SSL_set_bio(a, x, x);
    SSL_set_bio(b, y, y);
    SSL_set_connect_state(a);
    SSL_set_accept_state(b);
    SSL_set_verify(a, SSL_VERIFY_PEER, NULL);
    REQUIRE(SSL_set1_host(a, "localhost"));
    for (int i = 0; i < 32 && !(SSL_is_init_finished(a) && SSL_is_init_finished(b)); ++i) {
        advance(a);
        advance(b);
    }
    REQUIRE(SSL_is_init_finished(a) && SSL_is_init_finished(b));
    REQUIRE(SSL_get_verify_result(a) == X509_V_OK && SSL_version(a) == TLS1_3_VERSION);
    REQUIRE(SSL_get0_group_name(a) && !strcmp(SSL_get0_group_name(a), group));
    REQUIRE(SSL_get0_group_name(b) && !strcmp(SSL_get0_group_name(b), group));
    REQUIRE(!strcmp(SSL_get_cipher_name(a), "TLS_AES_128_GCM_SHA256"));
    unsigned char got[3];
    REQUIRE(SSL_write(a, message, 3) == 3 && SSL_read(b, got, sizeof got) == 3);
    REQUIRE(!memcmp(got, message, 3));
    SSL_free(a);
    SSL_free(b);
    X509_free(cert);
    EVP_PKEY_free(key);
    SSL_CTX_free(ctx);
    return 1;
}

void bridge_start(void) {
    start();
}

int bridge_kem(const char* selected) {
    return encapsulation(OQS_KEM_new(selected));
}

int bridge_group(const char* selected) {
    return negotiate(selected);
}

#include "ct03_component.h"
#include "ct04_impl.h"
#include <gcrypt.h>
static int compare_backends(void) {
    unsigned char a[32], b[32];
    size_t n = 0;
    REQUIRE(gcry_check_version(NULL));
    gcry_md_hash_buffer(GCRY_MD_SHA256, a, "abc", 3);
    REQUIRE(EVP_Q_digest(NULL, "SHA256", NULL, "abc", 3, b, &n));
    return n == 32 && !memcmp(a, b, n);
}
int bridge_component(void) {
    return component_check();
}
int bridge_reference(void) {
    return reference_check();
}
int bridge_compare(void) {
    return compare_backends();
}
