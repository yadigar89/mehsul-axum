# Mehsul Axum

A simple web server written in Rust with axum and SQLite. It lists products, adds new ones and deletes them.

## Görünüş

![Məhsul səhifəsi](docs/sehife.png)

## Endpoints

- `GET /` : ana səhifə
- `GET /salam/{ad}` : adla salamlayır
- `GET /mehsullar` : bazadakı məhsulları JSON kimi göstərir
- `POST /mehsullar` : yeni məhsul əlavə edir

## İşlətmə

```
cargo run
```

Sonra brauzerdə `http://localhost:3000` aç.

## Baza

Server ilk dəfə işə düşəndə `mehsullar.db` faylını və `mehsullar` cədvəlini özü yaradır. Ayrıca baza quraşdırmaq lazım deyil.

## Məhsul əlavə etmək

PowerShell-də (server işləyərkən, ayrı terminalda):

```
Invoke-RestMethod -Method Post -Uri http://localhost:3000/mehsullar -ContentType "application/json" -Body '{"ad":"Alma","qiymet":1.5}'
```