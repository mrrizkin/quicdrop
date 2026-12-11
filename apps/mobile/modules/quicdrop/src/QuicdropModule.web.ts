import { registerWebModule, NativeModule } from 'expo';

class QuicdropModule extends NativeModule<{}> {}

export default registerWebModule(QuicdropModule, 'QuicdropModule');
