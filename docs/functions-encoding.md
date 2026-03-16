# Encoding Tool Functions

## `src/tools/encoding/base64_codec.rs`

- `encode(input: &[u8]) -> String`
  - Standard Base64 encode.
- `decode(input: &str) -> Result<String, String>`
  - Base64 decode + UTF-8 validation.
- `Base64Codec()`
  - Encode/decode mode UI.

## `src/tools/encoding/url_encoder.rs`

- `url_encode(input) -> String`
- `url_decode(input) -> Result<String, String>`
- `UrlEncoder()`
  - Percent-encoding encode/decode UI.

## `src/tools/encoding/jwt_decoder.rs`

- `decode_part(part) -> Result<String, String>`
  - Base64url decode + JSON pretty-print.
- `decode_jwt(token) -> Option<JwtParts>`
  - Splits token into header/payload/signature triplet.
- `extract_claims_info(payload_json) -> Vec<(&'static str, String)>`
  - Extracts common claims (`iss`, `sub`, `aud`, `exp`, `iat`, `nbf`).
- `format_timestamp(ts) -> String`
  - Unix seconds -> ISO date string.
- `is_expired(exp) -> bool`
  - Expiration check against current time.
- `JwtDecoder()`
  - UI with structure status and claim summaries.

## `src/tools/encoding/number_base_converter.rs`

- `parse_input(input, base) -> Option<u128>`
  - Parses input with optional radix prefixes (`0b`, `0o`, `0x`) and separators.
- Formatting helpers:
  - `to_binary`, `to_binary_grouped`, `to_octal`, `to_decimal`, `to_hex`
- `NumberBaseConverter()`
  - Multi-base conversion UI.

## `src/tools/encoding/password_generator.rs`

- `generate_password(length, upper, lower, num, sym) -> String`
  - Builds random password from selected character sets.
- `PasswordGenerator()`
  - UI with length slider, charset toggles, regenerate/copy.

## `src/tools/encoding/qr_generator.rs`

- `EcLevel` enum + `EcLevel::from_key` + `EcLevel::to_qr`
  - Error-correction selection.
- `generate_qr_svg(data, ec) -> Result<String, String>`
  - Generates compact SVG QR code output.
- `download_svg(svg)`
  - Browser-side SVG file download.
- `QrGenerator()`
  - Input + correction controls + preview + copy/download.

## Metadata Constant

Every encoding module includes `META: ToolMeta` for catalog integration.
