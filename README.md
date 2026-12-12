# Mehsul Axum

A simple web server written in Rust with axum and SQLite. It lists products, adds new ones and deletes them.

## Görünüş

![Məhsul səhifəsi](docs/sehife.png)

## Endpoints

- `GET /` : ana səhifə
- `GET /salam/{ad}` : greets someone by name
- `GET /mehsullar` : returns all products as JSON
- `POST /mehsullar` : adds a new product

## How to run

```
cargo run
```

Then open `http://localhost:3000` in your browser.

## Baza

Server ilk dəfə işə düşəndə `mehsullar.db` faylını və `mehsullar` cədvəlini özü yaradır. Ayrıca baza quraşdırmaq lazım deyil.

## Məhsul əlavə etmək

PowerShell-də (server işləyərkən, ayrı terminalda):

```
Invoke-RestMethod -Method Post -Uri http://localhost:3000/mehsullar -ContentType "application/json" -Body '{"ad":"Alma","qiymet":1.5}'
```