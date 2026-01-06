const { Client } = require('pg');

const client = new Client({
  host: '127.0.0.1',
  port: 5432,
  user: 'admin',
  password: 'password',
  database: 'license_store',
  ssl: false // This matches Rust's ssl_mode=disable
});

client.connect()
  .then(() => console.log('✅ Node.js connected successfully!'))
  .catch(e => console.error('❌ Node.js Connection Failed:', e))
  .finally(() => client.end());