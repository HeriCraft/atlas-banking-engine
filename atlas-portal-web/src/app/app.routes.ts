import { Routes } from '@angular/router';
import { LayoutComponent } from './layout/layout.component';
import { authGuard } from './guards/auth.guard';

export const routes: Routes = [
  {
    path: 'login',
    loadComponent: () => import('./pages/login/login.component').then(m => m.LoginComponent)
  },
  {
    path: '',
    component: LayoutComponent,
    canActivate: [authGuard],
    children: [
      {
        path: '',
        loadComponent: () => import('./pages/dashboard-redirect.component').then(m => m.DashboardRedirectComponent)
      },
      {
        path: 'admin/dashboard',
        loadComponent: () => import('./pages/dashboard/dashboard.component').then(m => m.DashboardComponent),
        data: { roles: ['ROLE_SUPERADMIN', 'ROLE_ADMIN', 'ROLE_AGENT'] }
      },
      {
        path: 'customer/dashboard',
        loadComponent: () => import('./pages/customer/customer-dashboard.component').then(m => m.CustomerDashboardComponent),
        data: { roles: ['ROLE_CUSTOMER'] }
      },
      {
        path: 'onboarding',
        loadComponent: () => import('./pages/agent/customer-onboarding.component').then(m => m.CustomerOnboardingComponent),
        data: { roles: ['ROLE_SUPERADMIN', 'ROLE_ADMIN', 'ROLE_AGENT'] }
      },

      {
        path: 'transfers',
        loadComponent: () => import('./pages/transfers/transfers.component').then(m => m.TransfersComponent),
        data: { roles: ['ROLE_SUPERADMIN', 'ROLE_ADMIN', 'ROLE_AGENT', 'ROLE_CUSTOMER'] }
      },
      {
        path: 'history',
        loadComponent: () => import('./pages/history/history.component').then(m => m.HistoryComponent),
        data: { roles: ['ROLE_SUPERADMIN', 'ROLE_ADMIN', 'ROLE_AGENT', 'ROLE_CUSTOMER'] }
      },

      {
        path: 'audit',
        loadComponent: () => import('./pages/audit/audit.component').then(m => m.AuditComponent),
        data: { roles: ['ROLE_SUPERADMIN', 'ROLE_ADMIN'] }
      }
    ]
  },
  {
    path: '**',
    redirectTo: 'login'
  }
];
