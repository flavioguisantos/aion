# ADR-0024 — Cart quote JSON v1

Status — E10 experimental, local Linux x86_64 GNU development

The [cart-server template](../../examples/shared-cart/server/src/main.aion) extends [ADR-0010](0010-http-lifecycle.md) with one stateless operation. Enable it with `cart = true` in products.server and a single local core dependency, pricing. The compiler links the leaf library through public scalar imports and counts calls across both modules. It checks the import and callback signatures. Review changes to both sources before refreshing the lock because those checks cannot prove a pricing policy.

## POST /cart/quote

Send UTF-8 JSON with a single application/json Content-Type, no Content-Encoding and at most 16384 body bytes, including when chunked.

```json
{"items":[{"product_id":1,"quantity":2},{"product_id":2,"quantity":3}],"reference":"ação 🛒","total_cents":1000}
```

Use 1–100 items. Both item fields are required i32 integers. Optional fields are reference (up to 64 Unicode scalar values, echoed unchanged on success) and total_cents (i32). Reject null, duplicate keys, positional arrays and extra fields including client prices.

The adapter starts at zero and invokes AION quote(product_id, quantity, subtotal) for each item in order. The example catalog prices IDs 1 and 2 at 125 and 250 cents. The shared [total](../../examples/shared-cart/packages/pricing/src/lib.aion) checks quantity and multiplication. AION checks subtotal addition. Repeated IDs count separately. Zero quantity is valid. Compare the claimed total only after all items pass. No order or payment is stored.

| HTTP | JSON result |
|---|---|
| 200 | `{"total_cents":1000,"reference":"ação 🛒"}` for the example |
| 400 | error invalid_cart or invalid_body |
| 405 | error method_not_allowed, Allow POST |
| 409 | error total_mismatch |
| 413 | error body_too_large |
| 415 | error expected_json |
| 422 | error E-DOMAIN-UNKNOWN_PRODUCT, E-DOMAIN-NEGATIVE_QUANTITY or E-OVERFLOW |

Errors have one field, e.g. `{"error":"total_mismatch"}`. The [HTTP harness](../../tests/server_http.py) compares the locked pricing package to the Linux/WASI example, runs [versioned vectors](../../examples/shared-cart/server/vectors.json) and rebuilds with a changed server price.
