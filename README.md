# Backend CRUD api sederhana

Aplikasi dibangung menggunakan bahasa pemrogramman rust dan library axum. Server berjalan pada localhost:3000

## Penggunaan

Untuk menjalankan aplikasi, membutuhkan toolchain rust yang dapat di install dari [rustup.rs](https://rustup.rs/). 

### Menjalankan
Jalankan `cargo run -r` pada sebuah terminal. Aplikasi akan memulai kompilasi dan otomatis berjalan setelah selesai. Kemudian buka [localhost:3000](http://localhost:3000) untuk halaman dokumentasi swagger

### Request
kirim `POST` request kepada endpoint `/register` dengan request body JSON {"username" : "\<insert-username-here\>"}. Server akan mengirim respons berupa JSON berisi token dan username. Saat mengakses endpoint lainnya, header harus memiliki field `Authorization` dengan isi "Bearer \<insert-token-here\>"

### Endpoint
| Method | Endpoint | Body              |
|--------|----------|-------------------|
|POST    | /add     | Todo Item         |
|GET     | /get     | ----------------- |
|PATCH   | /replace | Index & Todo Item |
|DELETE  | /delete  | Index             |
