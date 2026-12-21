'use client';

import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { useState } from 'react';

/**
 * ReactQueryProvider - Client-side wrapper for QueryClient
 *
 * This component creates the QueryClient instance inside a Client Component
 * to avoid Next.js serialization issues when passing class instances
 * between Server and Client Components.
 *
 * The QueryClient is created using useState to ensure it's only created
 * on the client side after hydration completes.
 */
export function ReactQueryProvider({ children }: { children: React.ReactNode }) {
  // Create QueryClient instance on client side only
  const [queryClient] = useState(() => new QueryClient({
    defaultOptions: {
      queries: {
        refetchOnWindowFocus: false,
        retry: 2,
        staleTime: 5000,
      },
    },
  }));

  return (
    <QueryClientProvider client={queryClient}>
      {children}
    </QueryClientProvider>
  );
}
