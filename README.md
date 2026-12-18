# Mehsul Axum

A simple web server written in Rust with axum and SQLite. It lists products, adds new ones and deletes them.

[![Rust](https://github.com/yadigar89/mehsul-axum/actions/workflows/rust.yml/badge.svg)](https://github.com/yadigar89/mehsul-axum/actions)

## Screenshot

![Product page](docs/sehife.png)

## Endpoints

- `GET /` : ana səhifə
- `GET /salam/{ad}` : greets someone by name
- `GET /mehsullar` : returns all products as JSON
- `POST /mehsullar` : adds a new product
- `GET /mehsullar/{id}` : returns one product by its number
- `DELETE /mehsullar/{id}` : deletes one product by its number
- `GET /sehife` : shows the product list as a web page
- `POST /elave` : adds a product from the web form
- `POST /sil/{id}` : deletes a product from the web form

## How to run

```
cargo run
```

Then open `http://localhost:3000` in your browser.

## Database

The server creates the file `mehsullar.db` and the table `mehsullar` on its first start. You do not need to set up a database.

## Add a product

In PowerShell (while the server is running, in a separate terminal):

```
Invoke-RestMethod -Method Post -Uri http://localhost:3000/mehsullar -ContentType "application/json" -Body '{"ad":"Alma","qiymet":1.5}'
```