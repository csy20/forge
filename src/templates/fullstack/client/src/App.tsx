import { useState, useEffect } from 'react';

function App() {
  const [message, setMessage] = useState('');

  useEffect(() => {
    fetch('/api')
      .then((res) => res.json())
      .then((data) => setMessage(data.message))
      .catch(console.error);
  }, []);

  return (
    <div>
      <h1>{project-name} Frontend</h1>
      <p>Server says: {message}</p>
    </div>
  );
}

export default App;