import * as SplashScreen from 'expo-splash-screen';
import { SafeAreaProvider } from 'react-native-safe-area-context';

import { Shell } from './app/Shell';
import { QuicdropProvider } from './lib/state';

SplashScreen.setOptions({ duration: 250, fade: true });

export default function App() {
  return (
    <SafeAreaProvider>
      <QuicdropProvider>
        <Shell />
      </QuicdropProvider>
    </SafeAreaProvider>
  );
}
