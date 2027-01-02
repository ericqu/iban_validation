/*
 * libFuzzer harness for the C API, compiled as C against the public header and
 * linked with libiban_validation_c.a (built with ASan + coverage by `make fuzz_c`).
 *
 * Unlike the Rust c_ffi target, this goes through iban_validation.h, so a
 * mismatch between the header's struct/enum definitions and the Rust #[repr(C)]
 * layout shows up as the entry points disagreeing with each other.
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "iban_validation.h"

#define CHECK(cond)                                                            \
    do {                                                                       \
        if (!(cond)) {                                                         \
            fprintf(stderr, "CHECK failed: %s (line %d)\n", #cond, __LINE__);  \
            abort();                                                           \
        }                                                                      \
    } while (0)

static void check_view(const char *base, StringView v, uint8_t s, uint8_t e) {
    if (e == 0) {
        CHECK(v.ptr == NULL && v.len == 0);
    } else {
        CHECK(v.ptr == base + s);
        CHECK(v.len == (size_t)(e - s));
    }
}

static void check_owned(const char *owned, StringView v) {
    if (v.ptr == NULL) {
        CHECK(owned == NULL);
    } else {
        CHECK(owned != NULL && strlen(owned) == v.len);
        CHECK(memcmp(owned, v.ptr, v.len) == 0);
    }
}

int LLVMFuzzerTestOneInput(const uint8_t *data, size_t size) {
    /* Exact-size copies: `span` has no terminator, `z` has exactly one. */
    char *span = malloc(size ? size : 1);
    char *z = malloc(size + 1);
    if (!span || !z) abort();
    memcpy(span, data, size);
    memcpy(z, data, size);
    z[size] = '\0';
    size_t zlen = strlen(z);

    int valid_registry = 0;
    IbanValidationResult reg_short;

    for (uint32_t flags = 0; flags <= IBAN_ALLOW_NON_REGISTRY; flags++) {
        IbanValidationResultEx r;
        memset(&r, 0xA5, sizeof r);
        int code = iban_validate_span_ex(span, size, flags, &r);
        CHECK((code == Valid) == r.is_valid);
        if (code == Valid) {
            CHECK(size >= 15 && size <= 33);
            CHECK(r.bank_s <= r.bank_e && r.bank_e <= size);
            CHECK(r.branch_s <= r.branch_e && r.branch_e <= size);
            CHECK((r.result_flags & ~IBAN_RESULT_NON_REGISTRY) == 0);
            if (flags == 0) CHECK(r.result_flags == 0);
        }

        IbanValidationResultEx rs;
        memset(&rs, 0xA5, sizeof rs);
        int scode = iban_validate_short_ex(z, 0, flags, &rs);
        CHECK((scode == Valid) == rs.is_valid);
        CHECK((iban_validate_optimized_ex(z, 0, flags) == Valid) == (scode == Valid));
        if (zlen == size) {
            CHECK((scode == Valid) == (code == Valid));
        }

        IbanDataViewEx v;
        memset(&v, 0xA5, sizeof v);
        int vcode = iban_get_view_ex(z, flags, &v);
        CHECK((vcode == Valid) == (scode == Valid));
        if (vcode == Valid) {
            CHECK(v.iban.ptr == z && v.iban.len == zlen);
            check_view(z, v.bank_id, rs.bank_s, rs.bank_e);
            check_view(z, v.branch_id, rs.branch_s, rs.branch_e);
            CHECK(v.result_flags == rs.result_flags);
        } else {
            CHECK(v.iban.ptr == NULL && v.iban.len == 0);
            check_view(z, v.bank_id, 0, 0);
            check_view(z, v.branch_id, 0, 0);
            CHECK(v.result_flags == 0);
        }

        if (flags == 0) {
            valid_registry = (scode == Valid);
            memset(&reg_short, 0xA5, sizeof reg_short);
            int c = iban_validate_short(z, 0, &reg_short);
            CHECK((c == Valid) == valid_registry);
            CHECK(reg_short.is_valid == valid_registry);
            if (valid_registry) {
                CHECK(reg_short.bank_s == rs.bank_s && reg_short.bank_e == rs.bank_e);
                CHECK(reg_short.branch_s == rs.branch_s && reg_short.branch_e == rs.branch_e);
            }
        }
    }

    for (uint32_t flags = 0; flags <= IBAN_ALLOW_NON_REGISTRY; flags++) {
        IbanValidationResultEx r;
        int code = iban_validate_span_ex(span, size, flags, &r);
        int bytes = iban_validate_bytes(span, size, flags);
        CHECK(bytes == Valid || bytes < 0);
        CHECK((bytes == Valid) == (code == Valid));
        CHECK(iban_validate_bytes(span, size, flags | IBAN_ALLOW_DASHES) == IBAN_ERR_INVALID_FLAGS);

        int print = iban_validate_print(span, size, flags);
        CHECK(print == Valid || print < 0);
        if (code == Valid) CHECK(print == Valid);
        CHECK(iban_validate_print(span, size, flags | 0x4u) == IBAN_ERR_INVALID_FLAGS);
        int dashes = iban_validate_print(span, size, flags | IBAN_ALLOW_DASHES);
        CHECK(dashes == Valid || dashes < 0);
        if (print == Valid) CHECK(dashes == Valid);

        IbanData *copy = iban_new_ex(z, flags);
        CHECK((copy != NULL) == (iban_validate_optimized_ex(z, 0, flags) == Valid));
        iban_free(copy);
    }

    /* Registry-only legacy entry points agree with the short path. */
    CHECK((iban_validate(z) == Valid) == valid_registry);
    CHECK((iban_validate_optimized(z, 0) == Valid) == valid_registry);

    IbanValidationResult sr;
    memset(&sr, 0xA5, sizeof sr);
    CHECK((iban_validate_span(span, size, &sr) == Valid) == sr.is_valid);

    IbanDataView view;
    memset(&view, 0xA5, sizeof view);
    CHECK((iban_get_view(z, &view) == Valid) == valid_registry);

    IbanData *owned = iban_new(z);
    CHECK((owned != NULL) == valid_registry);
    if (owned) {
        CHECK(strcmp(owned->iban, z) == 0);
        check_owned(owned->bank_id, view.bank_id);
        check_owned(owned->branch_id, view.branch_id);
        iban_free(owned);
    }

    (void)iban_country_is_non_registry(z);

    int any_code = 0;
    memcpy(&any_code, data, size < sizeof any_code ? size : sizeof any_code);
    const char *msg = iban_error_message(any_code);
    CHECK(msg != NULL && strlen(msg) > 0);
    CHECK(iban_version() != NULL && strlen(iban_version()) > 0);
    CHECK(iban_registry_version() > 0);

    free(span);
    free(z);
    return 0;
}
