#include <stdio.h>
#include <string.h>
#undef NDEBUG /* the asserts are the tests */
#include <assert.h>
#include "../include/iban_validation.h"

void test_valid_ibans(void) {
    printf("Testing valid IBANs...\n");
    
    struct {
        const char* iban;
        const char* description;
    } valid_cases[] = {
        {"GB82WEST12345698765432", "UK IBAN"},
        {"DE89370400440532013000", "German IBAN"},
        {"FR1420041010050500013M02606", "French IBAN"},
        {"IT60X0542811101000000123456", "Italian IBAN"},
        {"ES9121000418450200051332", "Spanish IBAN"},
        {"NL91ABNA0417164300", "Dutch IBAN"},
        {"BE68539007547034", "Belgian IBAN"},
        {"CH9300762011623852957", "Swiss IBAN"},
        {"AT611904300234573201", "Austrian IBAN"},
        {"LU280019400644750000", "Luxembourg IBAN"},
        {"IE29AIBK93115212345678", "Irish IBAN"},
        {"PT50000201231234567890154", "Portuguese IBAN"},
        {"SE4550000000058398257466", "Swedish IBAN"},
        {"DK5000400440116243", "Danish IBAN"},
        {"NO9386011117947", "Norwegian IBAN"}
    };
    
    for (size_t i = 0; i < sizeof(valid_cases) / sizeof(valid_cases[0]); i++) {
        IbanValidationResult result;
        int status = iban_validate_short(valid_cases[i].iban, 0, &result);
        
        printf("  %s: %s -> Status: %d, Valid: %s\n", 
               valid_cases[i].description,
               valid_cases[i].iban, 
               status,
               result.is_valid ? "true" : "false");
        
        // Should return IBAN_VALID (1)
        assert(status == 1);
    }
}

void test_invalid_ibans(void) {
    printf("\nTesting invalid IBANs...\n");
    
    struct {
        const char* iban;
        const char* description;
        int expected_error;
    } invalid_cases[] = {
        {"GB82WEST12345698765433", "UK IBAN with wrong checksum", ModuloFailed},
        {"DE89370400440532013001", "German IBAN with wrong checksum", ModuloFailed},
        {"GB82WEST123456987654321", "UK IBAN too long", InvalidSize},
        {"GB82WEST1234569876543", "UK IBAN too short", InvalidSize},
        {"XX82WEST12345698765432", "Invalid country code", InvalidCountry},
        {"G182WEST12345698765432", "Invalid country code format", InvalidCountry},
        {"GBXXWEST12345698765432", "Non-numeric check digits", StructureIncorrect},
        {"GB00WEST12345698765432", "Forbidden check digits", InvalidChecksum},
        {"", "Empty string", MissingCountry},
        {"GB", "Too short", InvalidSize},
        {"GBAA", "Too short with letters", InvalidSize}
    };
    
    for (size_t i = 0; i < sizeof(invalid_cases) / sizeof(invalid_cases[0]); i++) {
        IbanValidationResult result;
        int status = iban_validate_short(invalid_cases[i].iban, 0, &result);
        
        printf("  %s: '%s' -> Status: %d\n", 
               invalid_cases[i].description,
               invalid_cases[i].iban, 
               status);
        
        assert(status == invalid_cases[i].expected_error);
        assert(!result.is_valid);
    }
}

void test_edge_cases(void) {
    printf("\nTesting edge cases...\n");
    
    IbanValidationResult result;
    int status;
    
    // Null pointer test
    status = iban_validate_short(NULL, 0, &result);
    printf("  NULL pointer -> Status: %d\n", status);
    assert(status == -2);
    
    // Test with explicit length
    const char* test_iban = "GB82WEST12345698765432";
    status = iban_validate_short(test_iban, strlen(test_iban), &result);
    printf("  Explicit length -> Status: %d\n", status);
    assert(status == 1);
    
    // Test with wrong explicit length
    status = iban_validate_short(test_iban, 10, &result);
    printf("  Wrong explicit length -> Status: %d\n", status);
    assert(status == InvalidSize);
    
    // Test with lowercase
    status = iban_validate_short("gb82west12345698765432", 0, &result);
    printf("  Lowercase IBAN -> Status: %d\n", status);
    assert(status == InvalidCountry);
    
    // Test with spaces (should fail)
    status = iban_validate_short("GB82 WEST 1234 5698 7654 32", 0, &result);
    printf("  IBAN with spaces -> Status: %d\n", status);
    assert(status < 0);
    
    // Test non-UTF8 characters (if possible in your environment)
    const char* bad_utf8 = "GB82\xFF\xFE"; // GB82 + invalid UTF-8
    status = iban_validate_short(bad_utf8, 0, &result);
    printf("  Invalid UTF-8 -> Status: %d\n", status);
    assert(status != Valid);

    // A NULL result is reported, not written to
    assert(iban_validate_short(test_iban, 0, NULL) == IBAN_ERR_NULL_POINTER);
    assert(iban_validate_short_ex(test_iban, 0, 0, NULL) == IBAN_ERR_NULL_POINTER);
    assert(iban_validate_span(test_iban, 22, NULL) == IBAN_ERR_NULL_POINTER);
    assert(iban_validate_span_ex(test_iban, 22, 0, NULL) == IBAN_ERR_NULL_POINTER);
}

void test_print_format(void) {
    printf("\nTesting the print format...\n");

    const char* spaced = "GB82 WEST 1234 5698 7654 32";
    assert(iban_validate_print(spaced, strlen(spaced), 0) == Valid);
    assert(iban_validate_print(spaced, strlen(spaced) - 1, 0) == InvalidSize);
    assert(iban_validate_print("", 0, 0) == InvalidSize);
    assert(iban_validate_print(NULL, 22, 0) == IBAN_ERR_NULL_POINTER);

    const char* dashes = "GB82-WEST-1234-5698-7654-32";
    assert(iban_validate_print(dashes, strlen(dashes), 0) == StructureIncorrect);
    assert(iban_validate_print(dashes, strlen(dashes), IBAN_ALLOW_DASHES) == Valid);
    assert(iban_validate_print(spaced, strlen(spaced), IBAN_ALLOW_DASHES) == Valid);
}

void test_bytes(void) {
    printf("\nTesting iban_validate_bytes...\n");

    /* Not null-terminated: only the given length is read */
    const char buffer[] = {'N','O','9','3','8','6','0','1','1','1','1','7','9','4','7'};
    assert(iban_validate_bytes(buffer, sizeof buffer, 0) == Valid);
    assert(iban_validate_bytes(buffer, sizeof buffer - 1, 0) == InvalidSize);
    assert(iban_validate_bytes(buffer, 0, 0) == InvalidSize);
    assert(iban_validate_bytes(NULL, 0, 0) == InvalidSize);
    assert(iban_validate_bytes(NULL, 15, 0) == IBAN_ERR_NULL_POINTER);

    const char* non_registry = "MA36012345678901234567890123";
    assert(iban_validate_bytes(non_registry, strlen(non_registry), 0) == InvalidCountry);
    assert(iban_validate_bytes(non_registry, strlen(non_registry), IBAN_ALLOW_NON_REGISTRY) == Valid);
}

void test_unknown_flags(void) {
    printf("\nTesting unknown flags...\n");

    const char* iban = "GB82WEST12345698765432";
    uint32_t unknown = IBAN_ALLOW_NON_REGISTRY | 0x4u;
    assert(iban_validate_bytes(iban, strlen(iban), unknown) == IBAN_ERR_INVALID_FLAGS);
    assert(iban_validate_print(iban, strlen(iban), unknown) == IBAN_ERR_INVALID_FLAGS);
    assert(iban_new_ex(iban, unknown) == NULL);
    /* Only for the print format */
    assert(iban_validate_bytes(iban, strlen(iban), IBAN_ALLOW_DASHES) == IBAN_ERR_INVALID_FLAGS);
    assert(iban_new_ex(iban, IBAN_ALLOW_DASHES) == NULL);
}

void test_owned_copy(void) {
    printf("\nTesting iban_new...\n");

    const char* non_registry = "MA36012345678901234567890123";
    assert(iban_new(non_registry) == NULL);
    IbanData* data = iban_new_ex(non_registry, IBAN_ALLOW_NON_REGISTRY);
    assert(data != NULL);
    assert(strcmp(data->iban, non_registry) == 0);
    assert(strcmp(data->bank_id, "012") == 0);
    assert(strcmp(data->branch_id, "345") == 0);
    iban_free(data);
    iban_free(NULL);
}

void test_bank_branch_extraction(void) {
    printf("\nTesting bank/branch extraction...\n");
    
    struct {
        const char* iban;
        const char* country;
    } test_cases[] = {
        {"GB82WEST12345698765432", "GB (UK)"},
        {"DE89370400440532013000", "DE (Germany)"},
        {"FR1420041010050500013M02606", "FR (France)"},
        {"IT60X0542811101000000123456", "IT (Italy)"}
    };
    
    for (size_t i = 0; i < sizeof(test_cases) / sizeof(test_cases[0]); i++) {
        IbanValidationResult result;
        int status = iban_validate_short(test_cases[i].iban, 0, &result);
        
        assert(status == Valid);
        if (status == Valid) {
            printf("  %s %s:\n", test_cases[i].country, test_cases[i].iban);
            printf("    Bank: positions %d-%d\n", result.bank_s, result.bank_e);
            printf("    Branch: positions %d-%d\n", result.branch_s, result.branch_e);
            
            // Extract and display if positions are valid
            if (result.bank_e > 0) {
                char bank_code[20];
                int bank_len = result.bank_e - result.bank_s;
                strncpy(bank_code, test_cases[i].iban + result.bank_s, bank_len);
                bank_code[bank_len] = '\0';
                printf("    Bank code: %s\n", bank_code);
            }
            
            if (result.branch_e > 0) {
                char branch_code[20];
                int branch_len = result.branch_e - result.branch_s;
                strncpy(branch_code, test_cases[i].iban + result.branch_s, branch_len);
                branch_code[branch_len] = '\0';
                printf("    Branch code: %s\n", branch_code);
            }
        }
    }
}

int main(void) {
    printf("IBAN Validation Test Suite\n");
    printf("==========================\n");
    
    test_valid_ibans();
    test_invalid_ibans();
    test_edge_cases();
    test_bank_branch_extraction();
    test_bytes();
    test_print_format();
    test_unknown_flags();
    test_owned_copy();
    assert(iban_registry_version() > 0);
    
    printf("\nAll tests completed!\n");
    return 0;
}
