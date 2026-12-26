import type { ComponentProps } from 'react';
import { FeatureProvider } from '../hooks/useFeatures';
import { AgentShareProvider } from './AgentShare';

export function AppProviders({ features, children }: ComponentProps<typeof FeatureProvider>) {
  return <FeatureProvider features={features}>
    <AgentShareProvider>{children}</AgentShareProvider>
  </FeatureProvider>;
}
