import { createRouter, createWebHashHistory } from 'vue-router'

const EmptyRoute = { render: () => null }

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [{ path: '/:pathMatch(.*)*', component: EmptyRoute }],
})
