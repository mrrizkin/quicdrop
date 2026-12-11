import { SafeAreaProvider } from 'react-native-safe-area-context';

import { Shell } from './app/Shell';
import { QuicdropProvider } from './lib/state';

export default function App() {
  return (
    <SafeAreaProvider>
      <QuicdropProvider>
        <Shell />
      </QuicdropProvider>
    </SafeAreaProvider>
  );
}
