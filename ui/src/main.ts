import { createPinia } from 'pinia'
import { createApp } from 'vue'
import App from './App.vue'
import { createAppI18n } from './i18n'
import './main.css'
import { router } from './router'

const app = createApp(App)
app.use(createPinia())
app.use(router)
app.use(createAppI18n('zh-CN'))
app.mount('#app')
