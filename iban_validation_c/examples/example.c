#include <stdio.h>
#include <string.h>
#include "../include/iban_validation.h"

int main(void) {
    const char* iban = "CY17002001280000001200527600";
    size_t len = strlen(iban);

    // 1. Only validate: 1 is valid, anything else is an error code
    int status = iban_validate(iban);
    printf("%s: %d (%s)\n", iban, status, iban_error_message(status));

    status = iban_validate("FR1234");
    printf("FR1234: %d (%s)\n", status, iban_error_message(status));

    // Same with a pointer and a length: the text needs no null terminator.
    // The last argument is flags: 0 accepts the countries of the registry only
    status = iban_validate_bytes(iban, len, 0);
    printf("With a length: %d\n", status);

    // Same for the print format, with spaces
    const char* spaced = "CY17 0020 0128 0000 0012 0052 7600";
    status = iban_validate_print(spaced, strlen(spaced), 0);
    printf("With spaces: %d\n", status);

    // 2. Validate and get the positions of the identifiers: nothing is copied
    IbanValidationResultEx result;
    status = iban_validate_span_ex(iban, len, 0, &result);
    if (status == 1) {
        // The end is 0 when the country does not define the identifier
        if (result.bank_e > 0) {
            printf("Bank ID: %.*s\n", result.bank_e - result.bank_s, iban + result.bank_s);
        }
        if (result.branch_e > 0) {
            printf("Branch ID: %.*s\n", result.branch_e - result.branch_s, iban + result.branch_s);
        }
    }

    // 3. Get a copy of the IBAN and of its identifiers, NULL when it is invalid
    IbanData* data = iban_new_ex(iban, 0);
    if (data != NULL) {
        printf("Copy of %s: bank %s, branch %s\n", data->iban,
               data->bank_id ? data->bank_id : "not available",
               data->branch_id ? data->branch_id : "not available");
        iban_free(data);
    }

    printf("Version %s, registry %u\n", iban_version(), (unsigned)iban_registry_version());
    return 0;
}
