import { inject } from '@angular/core';
import { Router, CanActivateFn } from '@angular/router';
import { AuthService } from '../services/auth.service';

export const authGuard: CanActivateFn = (route, state) => {
  const authService = inject(AuthService);
  const router = inject(Router);

  if (authService.isAuthenticated()) {
    // Check if the route has required roles
    const requiredRoles = route.data?.['roles'] as string[];
    
    if (requiredRoles && requiredRoles.length > 0) {
      const user = authService.user();
      if (!user) {
        return router.parseUrl('/login');
      }

      const hasRequiredRole = requiredRoles.some(role => user.roles.includes(role));
      
      if (!hasRequiredRole) {
        // If they don't have the required role, redirect them or deny access
        // For now we'll just redirect to dashboard assuming they have access to something
        return router.parseUrl('/dashboard');
      }
    }

    return true;
  }

  // Not authenticated, redirect to login
  return router.parseUrl('/login');
};
