import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import App from './App';

describe('App', () => {
  it('renders without crashing and redirects unauthenticated users to login', async () => {
    render(<App />);

    // Unauthenticated users hitting "/" are redirected through
    // ProtectedRoute to /login; the lazy-loaded Login page shows a heading.
    expect(await screen.findByText(/welcome back/i)).toBeInTheDocument();
  });
});
