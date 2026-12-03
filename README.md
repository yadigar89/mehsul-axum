# Mehsul Axum

axum və SQLite ilə yazılmış sadə veb server. Məhsulları göstərir və əlavə edir.

## Ünvanlar

- `GET /` : ana səhifə
- `GET /salam/{ad}` : adla salamlayır
- `GET /mehsullar` : bazadakı məhsulları JSON kimi göstərir
- `POST /mehsullar` : yeni məhsul əlavə edir

## İşlətmə

```
cargo run
```

Sonra brauzerdə `http://localhost:3000` aç.