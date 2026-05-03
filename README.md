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

## Experiment 2.2: Modifying the websocket port

### Changes made:
- Di `src/bin/server.rs`: ganti port dari `2000` ke `8080`
- Di `src/bin/client.rs`: ganti URL dari `ws://127.0.0.1:2000` ke `ws://127.0.0.1:8080`

### Explanation:
Karena WebSocket adalah protokol yang berbasis koneksi, ada dua sisi yang harus diubah portnya yaitu server dan client. Jika cuma salah satu yang diubah, client dan server bakal gagal connect karena tidak ada di port yang sama.

Kedua file menggunakan protokol WebSocket yang sama, yaitu `ws://`. Di `server.rs` protokolnya didefinisikan secara implicit lewat `ServerBuilder::new().accept(socket)` yang menghandle WebSocket handshake. Di `client.rs` protokolnya didefinisikan secara explicit di URI `ws://127.0.0.1:8080` dan dihandle oleh `ClientBuilder::from_uri()`.

## Experiment 2.3: Small Changes. Add some information to client

### Screenshots:
![Client with IP server image](/assets/images/withIp_server.png)
![Client with IP client 1 image](/assets/images/withIp_client1.png)
![Client with IP client 2 image](/assets/images/withIp_client2.png)

### Changes made:
Di `src/bin/server.rs`, baris broadcast diubah dari: `bcast_tx.send(text.into())?;` menjadi: `bcast_tx.send(format!("{addr}: {text}"))?;`

### Explanation:
Perubahan ini dilakukan supaya setiap client bisa tau pesan itu datang dari siapa. Sebelumnya, pesan yang diterima client hanya berisi pesannya saja tanpa info pengirim, jadi jika ada banyak client yang chat secara barengan, susah bedainnya. Dengan menambahkan `addr` (IP dan port pengirim) di depan pesan, sekarang tiap pesan jadi terlihat asalnya dari mana.