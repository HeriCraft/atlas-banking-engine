import { Component, inject, signal, OnInit } from '@angular/core';
import { RouterLink } from '@angular/router';
import { DecimalPipe } from '@angular/common';
import { ApiService } from '../../services/api.service';
import { AuthService } from '../../services/auth.service';

@Component({
  selector: 'app-customer-dashboard',
  standalone: true,
  imports: [RouterLink, DecimalPipe],
  template: `
    <div class="space-y-6 animate-[fadeIn_0.3s_ease-out]">
      <header>
        <h1 class="text-3xl font-bold">Welcome, {{ auth.user()?.username }}!</h1>
        <p class="text-foreground/60 mt-1">Here is your account overview.</p>
      </header>

      @if (isLoading()) {
        <div class="py-12 flex justify-center">
          <svg class="animate-spin h-8 w-8 text-primary" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
            <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
            <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
          </svg>
        </div>
      } @else if (error()) {
        <div class="p-4 bg-danger/10 text-danger border border-danger/20 rounded-xl text-sm mb-6">
          {{ error() }}
        </div>
      } @else {
        <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
          <!-- Balance Card -->
          <div class="p-8 bg-gradient-to-br from-primary to-indigo-600 rounded-2xl shadow-lg text-white relative overflow-hidden">
            <div class="absolute top-0 right-0 w-32 h-32 bg-white/10 rounded-full blur-2xl -mr-10 -mt-10"></div>
            <div class="relative z-10">
              <div class="text-white/80 text-sm font-medium mb-1">Available Balance</div>
              <div class="text-4xl font-bold mb-6">
                {{ ledger()?.balance | number:'1.2-2' }} <span class="text-lg text-white/80">{{ ledger()?.currency }}</span>
              </div>
              
              <div class="flex justify-between items-end">
                <div>
                  <div class="text-xs text-white/60 mb-1">Account Number</div>
                  <div class="font-mono text-sm">{{ ledger()?.account_id }}</div>
                </div>
                <a routerLink="/transfers" class="px-4 py-2 bg-white/20 hover:bg-white/30 backdrop-blur-sm rounded-lg text-sm font-medium transition-colors">
                  Send Money
                </a>
              </div>
            </div>
          </div>

          <!-- Quick Actions or Stats -->
          <div class="grid grid-cols-2 gap-4">
            <a routerLink="/history" class="p-6 bg-card rounded-2xl shadow-sm border border-border flex flex-col items-center justify-center hover:bg-black/5 dark:hover:bg-white/5 transition-colors group cursor-pointer">
              <div class="w-12 h-12 bg-primary/10 text-primary rounded-full flex items-center justify-center text-xl mb-3 group-hover:scale-110 transition-transform">
                📋
              </div>
              <span class="font-medium text-sm">View History</span>
            </a>
            <a routerLink="/transfers" class="p-6 bg-card rounded-2xl shadow-sm border border-border flex flex-col items-center justify-center hover:bg-black/5 dark:hover:bg-white/5 transition-colors group cursor-pointer">
              <div class="w-12 h-12 bg-primary/10 text-primary rounded-full flex items-center justify-center text-xl mb-3 group-hover:scale-110 transition-transform">
                💸
              </div>
              <span class="font-medium text-sm">New Transfer</span>
            </a>
          </div>
        </div>
      }
    </div>
  `
})
export class CustomerDashboardComponent implements OnInit {
  auth = inject(AuthService);
  private api = inject(ApiService);

  ledger = signal<any>(null);
  isLoading = signal(true);
  error = signal('');

  ngOnInit() {
    this.loadBalances();
  }

  loadBalances() {
    this.isLoading.set(true);
    this.error.set('');

    const accountId = this.auth.user()?.username; // In a real app, customer's sub/account ID is needed
    
    if (!accountId) {
      this.error.set('Could not determine account ID from session.');
      this.isLoading.set(false);
      return;
    }

    this.api.getCustomerLedger(accountId).subscribe({
      next: (res) => {
        this.isLoading.set(false);
        this.ledger.set(res);
      },
      error: (err) => {
        this.isLoading.set(false);
        this.error.set('Failed to fetch account balance. Endpoint may not be fully implemented.');
      }
    });
  }
}
