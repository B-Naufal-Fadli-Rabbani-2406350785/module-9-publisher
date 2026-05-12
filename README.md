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