import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

// Match the Rust struct
interface License {
  id: string;
  user_email: string;
  license_key: string;
  status: string;
}

function App() {
  const [licenses, setLicenses] = useState<License[]>([]);
  const [email, setEmail] = useState("");

  async function fetchLicenses() {
    try {
      const data = await invoke<License[]>("list_licenses");
      setLicenses(data);
    } catch (e) {
      console.error(e);
    }
  }

  async function create() {
    try {
      await invoke("create_license", { email });
      setEmail("");
      fetchLicenses(); // Refresh list
    } catch (e) {
      console.error(e);
    }
  }

  // Load on startup
  useEffect(() => {
    fetchLicenses();
  }, []);

  return (
    <div style={{ padding: 20 }}>
      <h1>Admin Dashboard</h1>
      
      <div style={{ marginBottom: 20 }}>
        <input 
          placeholder="User Email" 
          value={email}
          onChange={(e) => setEmail(e.target.value)}
        />
        <button onClick={create}>Generate License</button>
      </div>

      <table border={1} cellPadding={10} style={{ width: "100%", textAlign: "left" }}>
        <thead>
          <tr>
            <th>ID</th>
            <th>Email</th>
            <th>Key</th>
            <th>Status</th>
          </tr>
        </thead>
        <tbody>
          {licenses.map((L) => (
            <tr key={L.id}>
              <td>{L.id.substring(0, 8)}...</td>
              <td>{L.user_email}</td>
              <td>{L.license_key}</td>
              <td>{L.status}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export default App;