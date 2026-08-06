import { Component, inject } from '@angular/core';
import { RouterOutlet, RouterLink, RouterLinkActive, Router } from '@angular/router';
import { ThemeService } from '../services/theme.service';
import { AuthService } from '../services/auth.service';

interface MenuItem {
  path: string;
  label: string;
  icon: string;
  roles: string[];
}

@Component({
  selector: 'app-layout',
  standalone: true,
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  template: `
    <div class="flex h-screen overflow-hidden">
      <!-- Sidebar -->
      <aside class="w-64 bg-card border-r border-border hidden md:flex flex-col">
        <div class="p-6 border-b border-border">
          <h1 class="text-2xl font-bold bg-clip-text text-transparent bg-gradient-to-r from-primary to-indigo-400">
            Atlas Portal
          </h1>
        </div>
        <nav class="flex-1 p-4 space-y-2 overflow-y-auto">
          @for (item of menuItems; track item.path) {
            @if (canAccess(item.roles)) {
              <a [routerLink]="item.path" routerLinkActive="bg-primary/10 text-primary border-r-4 border-primary" class="flex items-center px-4 py-3 rounded-lg hover:bg-black/5 dark:hover:bg-white/5 transition-colors text-sm font-medium">
                <span class="mr-3">{{ item.icon }}</span> {{ item.label }}
              </a>
            }
          }
        </nav>
        <div class="p-4 border-t border-border">
          <button (click)="logout()" class="w-full flex items-center justify-center px-4 py-2 text-sm font-medium text-danger bg-danger/10 hover:bg-danger/20 rounded-lg transition-colors">
            Log out
          </button>
        </div>
      </aside>

      <!-- Main Content -->
      <main class="flex-1 flex flex-col relative overflow-hidden">
        <!-- Topbar -->
        <header class="h-16 flex items-center justify-between px-6 bg-card/80 backdrop-blur-md border-b border-border z-10">
          <div class="flex items-center md:hidden">
            <span class="text-xl font-bold">Atlas</span>
          </div>
          <div class="flex-1"></div>
          <div class="flex items-center space-x-4">
            <button (click)="themeService.toggleTheme()" class="p-2 rounded-full hover:bg-black/5 dark:hover:bg-white/5 transition-colors text-xl">
              @if (themeService.isDarkMode()) {
                <span>☀️</span>
              } @else {
                <span>🌙</span>
              }
            </button>
            <div class="h-8 w-8 rounded-full bg-gradient-to-tr from-primary to-emerald-400 p-0.5">
              <div class="h-full w-full rounded-full bg-card flex items-center justify-center text-xs font-bold uppercase">
                {{ userInitials() }}
              </div>
            </div>
          </div>
        </header>

        <!-- Page Content -->
        <div class="flex-1 overflow-y-auto p-6 md:p-8 bg-background">
          <router-outlet></router-outlet>
        </div>
      </main>
    </div>
  `
})
export class LayoutComponent {
  themeService = inject(ThemeService);
  authService = inject(AuthService);
  router = inject(Router);

  menuItems: MenuItem[] = [
    { path: '/admin/dashboard', label: 'Admin Dashboard', icon: '📊', roles: ['SUPERADMIN', 'ADMIN'] },
    { path: '/customer/dashboard', label: 'Customer Dashboard', icon: '🏠', roles: ['CUSTOMER'] },
    { path: '/transfers', label: 'Transfers', icon: '💸', roles: ['SUPERADMIN', 'ADMIN', 'AGENT', 'CUSTOMER'] },
    { path: '/history', label: 'History', icon: '📋', roles: ['SUPERADMIN', 'ADMIN', 'AGENT', 'CUSTOMER'] },
    { path: '/onboarding', label: 'Onboarding', icon: '📝', roles: ['SUPERADMIN', 'ADMIN', 'AGENT'] },
    { path: '/audit', label: 'Audit Trail', icon: '🛡️', roles: ['SUPERADMIN', 'ADMIN'] },
  ];

  canAccess(roles: string[]): boolean {
    if (!roles || roles.length === 0) return true;
    return roles.some(role => this.authService.hasRole(role));
  }

  userInitials(): string {
    const user = this.authService.user();
    if (user && user.username) {
      return user.username.substring(0, 2);
    }
    return 'U';
  }

  logout() {
    this.authService.clearSession();
    this.router.navigate(['/login']);
  }
}
