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
        redirectTo: 'dashboard',
        pathMatch: 'full'
      },
      {
        path: 'dashboard',
        loadComponent: () => import('./pages/dashboard/dashboard.component').then(m => m.DashboardComponent),
        data: { roles: ['ROLE_USER', 'ROLE_ADMIN'] }
      },
      {
        path: 'transfers',
        loadComponent: () => import('./pages/transfers/transfers.component').then(m => m.TransfersComponent),
        data: { roles: ['ROLE_USER', 'ROLE_ADMIN'] }
      },
      {
        path: 'history',
        loadComponent: () => import('./pages/history/history.component').then(m => m.HistoryComponent),
        data: { roles: ['ROLE_USER', 'ROLE_ADMIN'] }
      },
      {
        path: 'audit',
        loadComponent: () => import('./pages/audit/audit.component').then(m => m.AuditComponent),
        data: { roles: ['ROLE_ADMIN'] } // Only admins can see audit trail
      }
    ]
  },
  {
    path: '**',
    redirectTo: 'login'
  }
];
