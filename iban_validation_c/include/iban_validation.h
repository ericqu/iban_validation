/* IBAN Validation C API
 *
 * The version is given by iban_version().
 *
 * All the functions can be called from several threads at once. The library keeps no state:
 * only the data passed to a call must not be modified by another thread during the call.
 */

 #ifndef IBAN_VALIDATION_H
 #define IBAN_VALIDATION_H
 
 #ifdef __cplusplus
 extern "C" {
 #endif
 
 #include <stdint.h>
 #include <stddef.h>
 #include <stdbool.h>
 
 /**
  * Error codes for IBAN validation
  *
  * Whether an IBAN is valid is stable. For an invalid IBAN, the code is one of its actual
  * problems. If there are several, which one is reported is unspecified and may change
  * between functions or versions. ModuloFailed is reported only when the country, length
  * and characters are all correct.
  */
 enum IbanErrorCode {
     Valid = 1,             /* IBAN is valid */
     Invalid = 0,           /* IBAN is invalid for unspecified reason: not UTF-8, or a length no
                               IBAN has with iban_get_view. Removed in 1.0: these give -3, -4 or -5 */
     TooShort = -1,         /* never returned, removed in 1.0 */
     MissingCountry = -2,   /* IBAN is missing country code */
     InvalidCountry = -3,   /* IBAN has invalid country code */
     StructureIncorrect = -4, /* IBAN structure is incorrect for the country */
     InvalidSize = -5,      /* IBAN length is invalid for the country */
     ModuloFailed = -6,     /* IBAN checksum (mod-97) is incorrect */
     InvalidChecksum = -7,  /* IBAN checksum is invalid (00, 01, or 99 not allowed) */
     IBAN_ERR_NULL_POINTER = -8, /* a required pointer is NULL, see each function */
     IBAN_ERR_INVALID_FLAGS = -9, /* flags has a bit the function does not know */
 };

 /**
  * Zero-copy string view structure
  */
 typedef struct {
     const char* ptr;       /* Pointer to string data */
     size_t len;            /* Length of string (excluding null terminator) */
 } StringView;

 /**
  * Zero-copy IBAN data view structure
  */
 typedef struct {
     StringView iban;       /* The full IBAN string view */
     StringView bank_id;    /* Bank identifier view */
     StringView branch_id;  /* Branch identifier view */
 } IbanDataView;

 /**
  * Same as IbanDataView, plus result_flags (see IBAN_RESULT_* below) reporting
  * the matched country's classification. Filled by iban_get_view_ex.
  */
 typedef struct {
     StringView iban;
     StringView bank_id;
     StringView branch_id;
     uint32_t result_flags;
 } IbanDataViewEx;

 /**
  * hold short return value for the iban validation avoiding copy of chars
  */
 typedef struct {
     bool is_valid;       /* is it a valid iban */
     uint8_t bank_s;      /* bank id starting point */
     uint8_t bank_e;      /* bank id end point, when zero it is not available */
     uint8_t branch_s;    /* branch id starting point */
     uint8_t branch_e;    /* branch id end point, when zero is not available */
 } IbanValidationResult;

 /**
  * Same as IbanValidationResult, plus result_flags (see IBAN_RESULT_* below)
  * reporting the matched country's classification. Used by the _ex entry points.
  */
 typedef struct {
     bool is_valid;
     uint8_t bank_s;
     uint8_t bank_e;
     uint8_t branch_s;
     uint8_t branch_e;
     uint32_t result_flags;
 } IbanValidationResultEx;

 /**
  * Pass to the _ex entry points (via `flags`) to additionally accept 22
  * countries whose account numbers have the shape of an IBAN but are not in
  * the official SWIFT IBAN registry (community-sourced, weaker guarantees). Registry-only (the
  * default) when unset.
  *
  * Leave the other bits of `flags` to 0. iban_validate_bytes and iban_validate_print return
  * IBAN_ERR_INVALID_FLAGS for them, and iban_new_ex returns NULL. The other functions ignore
  * them, until 1.0.
  */
 #define IBAN_ALLOW_NON_REGISTRY 0x1u

 /**
  * Pass to iban_validate_print (via `flags`) to ignore dashes (-) as well as spaces. It is an
  * unknown bit for the other functions, which expect the electronic format.
  */
 #define IBAN_ALLOW_DASHES 0x2u

 /**
  * Set on IbanValidationResultEx::result_flags / IbanDataViewEx::result_flags
  * when the matched country is one of the opt-in, non-registry countries.
  */
 #define IBAN_RESULT_NON_REGISTRY 0x1u

 /**
  * Structure to hold IBAN data (with allocations)
  */
 typedef struct {
     char* iban;       /* The full IBAN string */
     char* bank_id;    /* Bank identifier, NULL if not available */
     char* branch_id;  /* Branch identifier, NULL if not available */
 } IbanData;
 
 /**
  * Validates an IBAN string
  * 
  * @param iban_str A null-terminated string containing the IBAN to validate
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate(const char* iban_str);

 /**
  * Optimized IBAN validation using short zero-copy approach
  * Removed in 1.0: use iban_validate_span_ex.
  *
  * @param iban_str The IBAN to validate; it must be null-terminated when len is 0
  * @param len Length of the string (if known), pass 0 to auto-detect length. An empty buffer
  *   that is not null-terminated must not be passed with 0, as it would be read past its
  *   end: use iban_validate_span, where 0 means empty
  * @param result the results needed to build the branch_id and bank_id (when available)
  *   (IBAN_ERR_NULL_POINTER is returned when it is NULL)
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate_short(const char* iban_str, size_t len, IbanValidationResult* result);

 /**
  * Same as iban_validate_short, with flags selecting the accepted country set
  * (see IBAN_ALLOW_NON_REGISTRY) and result_flags on the output classifying
  * the matched country (see IBAN_RESULT_NON_REGISTRY).
  * Removed in 1.0: use iban_validate_span_ex.
  *
  * @param iban_str The IBAN to validate; it must be null-terminated when len is 0
  * @param len Length of the string (if known), pass 0 to auto-detect length. An empty buffer
  *   that is not null-terminated must not be passed with 0, as it would be read past its
  *   end: use iban_validate_span, where 0 means empty
  * @param flags Bitmask of IBAN_ALLOW_NON_REGISTRY
  * @param result the results needed to build the branch_id and bank_id (when available)
  *   (IBAN_ERR_NULL_POINTER is returned when it is NULL)
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate_short_ex(const char* iban_str, size_t len, uint32_t flags, IbanValidationResultEx* result);

 /**
  * Optimized IBAN validation using zero-copy approach
  * Removed in 1.0: use iban_validate_bytes.
  *
  * @param iban_str The IBAN to validate; it must be null-terminated when len is 0
  * @param len Length of the string (if known), pass 0 to auto-detect length. An empty buffer
  *   that is not null-terminated must not be passed with 0, as it would be read past its
  *   end: use iban_validate_span, where 0 means empty
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate_optimized(const char* iban_str, size_t len);

 /**
  * Same as iban_validate_optimized, with flags selecting the accepted country
  * set (see IBAN_ALLOW_NON_REGISTRY).
  * Removed in 1.0: use iban_validate_bytes.
  *
  * @param iban_str The IBAN to validate; it must be null-terminated when len is 0
  * @param len Length of the string (if known), pass 0 to auto-detect length. An empty buffer
  *   that is not null-terminated must not be passed with 0, as it would be read past its
  *   end: use iban_validate_span, where 0 means empty
  * @param flags Bitmask of IBAN_ALLOW_NON_REGISTRY
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate_optimized_ex(const char* iban_str, size_t len, uint32_t flags);

 /**
  * Zero-copy IBAN validation over an explicit byte span.
  *
  * Purpose-built for callers whose buffers are NOT null-terminated (e.g. DuckDB's
  * duckdb_string_t/string_t, a pointer+length pair with no guaranteed trailing NUL).
  * Unlike iban_validate_short, len == 0 always means "empty input" (rejected
  * immediately) and never triggers NUL-scanning. Never reads more than len bytes.
  *
  * @param iban_str Pointer to len bytes of IBAN data (need not be null-terminated)
  * @param len Exact number of valid bytes at iban_str
  * @param result the results needed to build the branch_id and bank_id (when available)
  *   (IBAN_ERR_NULL_POINTER is returned when it is NULL)
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate_span(const char* iban_str, size_t len, IbanValidationResult* result);

 /**
  * Validates an IBAN over an explicit byte span, without giving the positions of its
  * identifiers: use iban_validate_span_ex for them. Nothing is copied.
  *
  * @param iban_str Pointer to len bytes of IBAN data (need not be null-terminated)
  * @param len Exact number of valid bytes at iban_str; 0 means empty, which is not valid
  * @param flags Bitmask of IBAN_ALLOW_NON_REGISTRY
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate_bytes(const char* iban_str, size_t len, uint32_t flags);

 /**
  * Validates an IBAN in print format, over an explicit byte span: spaces are ignored
  * anywhere, and dashes too with IBAN_ALLOW_DASHES. An input longer than 65 bytes, separators
  * included, is rejected. To get the identifiers, remove the separators and use
  * iban_validate_span_ex.
  *
  * @param iban_str Pointer to len bytes of IBAN data (need not be null-terminated)
  * @param len Exact number of valid bytes at iban_str
  * @param flags Bitmask of IBAN_ALLOW_NON_REGISTRY and IBAN_ALLOW_DASHES
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate_print(const char* iban_str, size_t len, uint32_t flags);

 /**
  * Same as iban_validate_span, with flags selecting the accepted country set
  * (see IBAN_ALLOW_NON_REGISTRY) and result_flags on the output classifying
  * the matched country (see IBAN_RESULT_NON_REGISTRY).
  *
  * @param iban_str Pointer to len bytes of IBAN data (need not be null-terminated)
  * @param len Exact number of valid bytes at iban_str
  * @param flags Bitmask of IBAN_ALLOW_NON_REGISTRY
  * @param result the results needed to build the branch_id and bank_id (when available)
  *   (IBAN_ERR_NULL_POINTER is returned when it is NULL)
  * @return Status code (see IbanErrorCode enum values)
  */
 int iban_validate_span_ex(const char* iban_str, size_t len, uint32_t flags, IbanValidationResultEx* result);

 /**
  * Gets IBAN information without copying strings
  * Note: The returned data is only valid while iban_str is valid
  *
  * Legacy/null-terminated-buffer path. Not recommended for buffers that aren't
  * null-terminated (e.g. DuckDB's string_t) - use iban_validate_short/
  * iban_validate_span instead for that calling convention.
  *
  * @param iban_str A null-terminated string containing the IBAN
  * @param out_data Pointer to an IbanDataView structure to fill
  *   (always overwritten; a view is {NULL, 0} when not available or on error)
  *   (MissingCountry is returned when it is NULL)
  * @return 1 if valid, 0 or negative error code otherwise
  */
 int iban_get_view(const char* iban_str, IbanDataView* out_data);

 /**
  * Same as iban_get_view, with flags selecting the accepted country set (see
  * IBAN_ALLOW_NON_REGISTRY) and result_flags on the output classifying the
  * matched country (see IBAN_RESULT_NON_REGISTRY).
  *
  * @param iban_str A null-terminated string containing the IBAN
  * @param flags Bitmask of IBAN_ALLOW_NON_REGISTRY
  * @param out_data Pointer to an IbanDataViewEx structure to fill
  *   (always overwritten; a view is {NULL, 0} when not available or on error)
  *   (MissingCountry is returned when it is NULL)
  * @return 1 if valid, 0 or negative error code otherwise
  */
 int iban_get_view_ex(const char* iban_str, uint32_t flags, IbanDataViewEx* out_data);

 /**
  * Reports whether a two-letter country code (as the first two characters of a
  * null-terminated string) identifies one of the opt-in, non-registry
  * countries. Always false when the library was built without the
  * `non_registry` Cargo feature.
  *
  * @param cc A null-terminated string whose first two characters are the country code
  * @return true if the country is a non-registry country
  */
 bool iban_country_is_non_registry(const char* cc);

 /**
  * Creates a new IBAN structure from a string, for the countries of the registry
  * 
  * @param iban_str A null-terminated string containing the IBAN
  * @return A pointer to an IbanData structure if valid, NULL otherwise
  * 
  * Note: The caller is responsible for freeing the memory by calling iban_free. Do not use
  * free() on the structure or on its strings, and do not modify the strings.
  */
 IbanData* iban_new(const char* iban_str);

 /**
  * Same as iban_new, with flags selecting the accepted country set (see
  * IBAN_ALLOW_NON_REGISTRY). Also returns NULL when flags has an unknown bit.
  */
 IbanData* iban_new_ex(const char* iban_str, uint32_t flags);
 
 /**
  * Frees the memory allocated for an IbanData structure, strings included. NULL is ignored
  * 
  * @param iban_data Pointer to the IbanData structure to free
  */
 void iban_free(IbanData* iban_data);
 
 /**
  * Gets error message for a specific error code
  * 
  * @param error_code The error code returned by iban_validate
  * @return A null-terminated string with the error message (do not free this string)
  */
 const char* iban_error_message(int error_code);
 
 /**
  * Gets library version
  * 
  * @return A null-terminated string with the version number of the library (do not free this string)
  */
 const char* iban_version(void);

 /**
  * Gets the version of the SWIFT IBAN registry the country data comes from
  *
  * @return The version number, e.g. 103
  */
 uint32_t iban_registry_version(void);

 #ifdef __cplusplus
 }
 #endif
 
 #endif /* IBAN_VALIDATION_H */