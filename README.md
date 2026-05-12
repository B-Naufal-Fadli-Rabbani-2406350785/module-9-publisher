**Preparing the publisher**

a. Pada satu kali program publisher dijalankan, program mengirim 5 data/message ke message broker karena terdapat 5 pemanggilan:

p.publish_event(...)

Setiap message berisi data:
user_id
user_name

jadi total ada 5 event user_created yang dikirim ke broker.

b. URL: amqp://guest:guest@localhost:5672
yang sama pada publisher dan subscriber berarti:
- publisher dan subscriber terhubung ke message broker yang sama. keduanya menggunakan: protokol AMQP, username/password yang sama (guest), host yang sama (localhost), port yang sama (5672)

Karena menggunakan broker yang sama, message yang dikirim publisher bisa diterima oleh subscriber.

**Screeenshot RabbitMQ**
![alt text](image.png)

**Sending and processing event**
![alt text](image-1.png)
Saat program publisher dieksekusi, sistem akan mengirimkan sejumlah event ke message broker RabbitMQ. Di sisi lain, subscriber bertindak sebagai listener aktif yang memantau queue dan memproses setiap pesan yang masuk secara asinkron.

Output pada konsol menunjukkan bahwa seluruh event berhasil dipublikasikan oleh publisher dan diterima oleh subscriber untuk diproses satu per satu. Hal ini membuktikan bahwa mekanisme pengiriman pesan antar-layanan melalui message broker telah berjalan dengan benar.

**Monitoring chart based on publisher**
![alt text](image-2.png)
Saat program publisher dijalankan, terjadi pengiriman sejumlah event secara simultan ke message broker RabbitMQ. Hal ini memicu munculnya spike pada grafik pemantauan di dashboard RabbitMQ karena adanya peningkatan volume pesan masuk yang signifikan dalam waktu singkat.

Lonjakan tersebut memvisualisasikan fase burst, di mana publisher mendorong seluruh pesan ke dalam queue sebelum akhirnya pesan-pesan tersebut dikonsumsi dan diproses secara bertahap oleh subscriber. Fenomena ini menunjukkan efisiensi message broker dalam menangani beban kerja yang datang secara mendadak tanpa mengganggu stabilitas sistem secara keseluruhan.