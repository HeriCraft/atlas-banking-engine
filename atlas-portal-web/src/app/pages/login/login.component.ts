import { Component, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { FormsModule } from '@angular/forms';
import { ApiService } from '../../services/api.service';
import { AuthService } from '../../services/auth.service';

@Component({
  selector: 'app-login',
  standalone: true,
  imports: [FormsModule],
  template: `
    <div class="min-h-screen bg-background flex items-center justify-center p-4 relative overflow-hidden">
      <!-- Background decorations -->
      <div class="absolute -top-[20%] -left-[10%] w-[50%] h-[50%] rounded-full bg-primary/20 blur-[120px]"></div>
      <div class="absolute -bottom-[20%] -right-[10%] w-[50%] h-[50%] rounded-full bg-indigo-500/20 blur-[120px]"></div>

      <div class="glass w-full max-w-md p-8 rounded-2xl shadow-2xl relative z-10 animate-[fadeIn_0.5s_ease-out]">
        <div class="text-center mb-8">
          <h1 class="text-3xl font-extrabold bg-clip-text text-transparent bg-gradient-to-r from-primary to-indigo-400">
            Atlas Portal
          </h1>
          <p class="text-sm text-foreground/60 mt-2">Sign in to manage your system.</p>
        </div>

        <form (ngSubmit)="onLogin()" #loginForm="ngForm" class="space-y-6">
          <div>
            <label class="block text-sm font-medium mb-2">Username</label>
            <input 
              type="text" 
              name="username" 
              [(ngModel)]="username" 
              required
              [attr.aria-invalid]="loginForm.submitted && !username ? 'true' : null"
              class="w-full px-4 py-3 bg-card border border-border rounded-xl focus:ring-2 focus:ring-primary focus:border-transparent outline-none transition-all"
              placeholder="admin"
            />
          </div>
          
          <div>
            <label class="block text-sm font-medium mb-2">Password</label>
            <input 
              type="password" 
              name="password" 
              [(ngModel)]="password" 
              required
              [attr.aria-invalid]="loginForm.submitted && !password ? 'true' : null"
              class="w-full px-4 py-3 bg-card border border-border rounded-xl focus:ring-2 focus:ring-primary focus:border-transparent outline-none transition-all"
              placeholder="••••••••"
            />
          </div>

          @if (error()) {
            <div aria-live="polite" class="p-3 bg-danger/10 text-danger border border-danger/20 rounded-lg text-sm">
              {{ error() }}
            </div>
          }

          <button 
            type="submit" 
            [disabled]="isLoading() || loginForm.invalid"
            class="w-full py-3 px-4 bg-primary hover:bg-primary/90 text-primary-foreground font-semibold rounded-xl shadow-lg shadow-primary/25 transition-all active:scale-[0.98] disabled:opacity-70 flex items-center justify-center">
            @if (isLoading()) {
              <svg class="animate-spin -ml-1 mr-3 h-5 w-5 text-white" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
                <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
                <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
              </svg>
              Signing in...
            } @else {
              Sign In
            }
          </button>
        </form>
      </div>
    </div>
  `,
  styles: [`
    @keyframes fadeIn {
      from { opacity: 0; transform: translateY(10px); }
      to { opacity: 1; transform: translateY(0); }
    }
  `]
})
export class LoginComponent {
  username = '';
  password = '';
  
  isLoading = signal(false);
  error = signal('');

  private router = inject(Router);
  private api = inject(ApiService);
  private authService = inject(AuthService);

  onLogin() {
    this.isLoading.set(true);
    this.error.set('');

    // Calling authentic endpoint as requested.
    this.api.login({ username: this.username, password: this.password }).subscribe({
      next: (res) => {
        this.isLoading.set(false);
        this.authService.setSession(res.accessToken, res.refreshToken, res.user);
        this.router.navigate(['/dashboard']);
      },
      error: (err) => {
        this.isLoading.set(false);
        // Fallback for when the endpoint is not yet available, we just log in for dev purposes
        // But since the prompt said "be authentic from start, do not create a mock", we will display the error.
        this.error.set('Authentication failed or endpoint not implemented yet.');
      }
    });
  }
}
