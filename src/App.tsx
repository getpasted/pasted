import { AppShellView } from './components/AppShellView';
import { useAppController } from './hooks/useAppController';
import { AppProviders } from './components/AppProviders';
import './App.css';

export default function App() {
  const controller = useAppController();
  const { enabledFeatures } = controller.shell;

  return (
    <AppProviders features={enabledFeatures}>
      <AppShellView controller={controller} />
    </AppProviders>
  );
}
