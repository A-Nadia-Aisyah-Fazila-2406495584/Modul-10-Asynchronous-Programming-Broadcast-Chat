# Modul 10 Asynchronous Programming - Tutorial Broadcast Chat

## Experiment 2.1: Original Code

### How to run:
1. Buka 4 terminal terpisah:
2. Jalankan terminal 1 (server): `cargo run --bin server`
3. Jalankan terminal 2, 3, dan 4 (client): `cargo run --bin client`

### Screenshots:
![Server image](/assets/images/original_server.png)
![Client 1 image](/assets/images/original_client1.png)
![Client 2 image](/assets/images/original_client2.png)
![Client 3 image](/assets/images/original_client3.png)

### What happens:
Waktu server dijalankan, server mulai listen di port 2000. Setiap client yang connect langsung dapat pesan "Welcome to chat! Type a message" dari server.

Ketika salah satu client ketik sesuatu lalu enter, pesannya dikirim ke server. Server kemudian broadcast pesan itu ke semua client yang lagi connect. Makanya discreenshot bisa terlihat bahwa semua client bisa menerima pesan dari client lain dengan prefix "From server: ...".

Di sisi server juga terlihat log siapa yang kirim pesan tersebut, contohnya "From client 127.0.0.1:50334 hello from client 1", yang nunjukin IP dan port dari client pengirimnya.