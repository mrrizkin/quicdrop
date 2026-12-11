import { NativeModule, requireNativeModule } from 'expo';

declare class QuicdropModule extends NativeModule<{}> {}

export default requireNativeModule<QuicdropModule>('Quicdrop');
