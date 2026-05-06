import express, { Application, Request, Response } from 'express';
import dotenv from 'dotenv';

dotenv.config();

const app: Application = express();
const port = process.env.PORT || 3000;

app.use(express.json());

app.get('/health', (_req: Request, res: Response) => {
  res.status(200).json({ status: 'ok', message: 'Server is healthy' });
});

app.get('/', (_req: Request, res: Response) => {
  res.json({ message: 'Welcome to {project-name}' });
});

app.listen(port, () => {
  console.log(`Server running on port ${port}`);
});

export default app;