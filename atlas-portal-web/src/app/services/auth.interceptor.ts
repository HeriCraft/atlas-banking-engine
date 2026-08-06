import { HttpErrorResponse, HttpInterceptorFn } from '@angular/common/http';
import { inject } from '@angular/core';
import { Router } from '@angular/router';
import { catchError, throwError, switchMap, BehaviorSubject, filter, take } from 'rxjs';
import { v4 as uuidv4 } from 'uuid';
import { AuthService } from './auth.service';
import { HttpClient } from '@angular/common/http';

export const authInterceptor: HttpInterceptorFn = (req, next) => {
  const authService = inject(AuthService);
  const router = inject(Router);
  
  // Clone the request to modify headers
  let clonedReq = req;

  // Add Authorization header if we have a token and it's not the login endpoint
  const token = authService.accessToken();
  if (token && !req.url.includes('/auth/login')) {
    clonedReq = clonedReq.clone({
      setHeaders: {
        Authorization: `Bearer ${token}`
      }
    });
  }

  // Add Idempotency Key for mutations
  if (['POST', 'PUT', 'PATCH', 'DELETE'].includes(req.method.toUpperCase())) {
    clonedReq = clonedReq.clone({
      setHeaders: {
        'X-Idempotency-Key': uuidv4()
      }
    });
  }

  return next(clonedReq).pipe(
    catchError((error: HttpErrorResponse) => {
      // Handle 403 Forbidden
      if (error.status === 403) {
        // Redirect to dashboard (DashboardRedirectComponent handles role-based routing)
        router.navigate(['/']);
        return throwError(() => error);
      }

      // Basic 401 handler - in a real app, you'd manage a refresh token queue
      // to avoid multiple simultaneous refresh requests
      if (error.status === 401 && !req.url.includes('/auth/login')) {
        const http = inject(HttpClient);
        const refreshToken = authService.refreshToken();
        
        if (refreshToken) {
          // Attempt refresh
          return http.post<any>('http://localhost:8080/v1/auth/refresh', { token: refreshToken }).pipe(
            switchMap((res: any) => {
              authService.setSession(res.accessToken, res.refreshToken, res.user);
              // Retry the original request
              const newReq = clonedReq.clone({
                setHeaders: { Authorization: `Bearer ${res.accessToken}` }
              });
              return next(newReq);
            }),
            catchError((refreshErr) => {
              authService.clearSession();
              router.navigate(['/login']);
              return throwError(() => refreshErr);
            })
          );
        } else {
          authService.clearSession();
          router.navigate(['/login']);
        }
      }
      return throwError(() => error);
    })
  );
};
