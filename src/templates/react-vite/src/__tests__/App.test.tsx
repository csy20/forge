import { render, screen } from '@testing-library/react';
import App from '../App';

describe('App', () => {
  it('renders app title', () => {
    render(<App />);
    const title = screen.getByText(/{project-name}/);
    expect(title).toBeInTheDocument();
  });

  it('renders hello world message', () => {
    render(<App />);
    const message = screen.getByText('Hello, World!');
    expect(message).toBeInTheDocument();
  });

  it('renders counter button', () => {
    render(<App />);
    const button = screen.getByText(/Count:/);
    expect(button).toBeInTheDocument();
  });
});