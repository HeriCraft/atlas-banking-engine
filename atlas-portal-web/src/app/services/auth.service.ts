import { Injectable, signal, computed } from '@angular/core';

export interface User {
  username: string;
  roles: string[];
}

@Injectable({
  providedIn: 'root'
})
export class AuthService {
  // State
  private _accessToken = signal<string | null>(null);
  private _refreshToken = signal<string | null>(null);
  private _user = signal<User | null>(null);

  // Computed state for easy access
  readonly accessToken = computed(() => this._accessToken());
  readonly refreshToken = computed(() => this._refreshToken());
  readonly user = computed(() => this._user());
  readonly isAuthenticated = computed(() => !!this._accessToken());
  
  readonly hasRoleAdmin = computed(() => {
    const u = this._user();
    return u ? u.roles.includes('ROLE_ADMIN') : false;
  });

  hasRole(role: string): boolean {
    const u = this._user();
    return u ? u.roles.includes(role) || u.roles.includes(`ROLE_${role}`) : false;
  }

  constructor() {
    this.loadTokens();
  }

  setSession(accessToken: string, refreshToken: string, user: User) {
    this._accessToken.set(accessToken);
    this._refreshToken.set(refreshToken);
    this._user.set(user);
    
    // In a real application, you might use localStorage or sessionStorage.
    // We store it here so it persists across reloads for dev.
    localStorage.setItem('accessToken', accessToken);
    localStorage.setItem('refreshToken', refreshToken);
    localStorage.setItem('user', JSON.stringify(user));
  }

  clearSession() {
    this._accessToken.set(null);
    this._refreshToken.set(null);
    this._user.set(null);
    localStorage.removeItem('accessToken');
    localStorage.removeItem('refreshToken');
    localStorage.removeItem('user');
  }

  private loadTokens() {
    const accessToken = localStorage.getItem('accessToken');
    const refreshToken = localStorage.getItem('refreshToken');
    const userStr = localStorage.getItem('user');

    if (accessToken && refreshToken && userStr) {
      this._accessToken.set(accessToken);
      this._refreshToken.set(refreshToken);
      try {
        this._user.set(JSON.parse(userStr));
      } catch(e) {
        this.clearSession();
      }
    }
  }
}
