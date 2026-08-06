import { Component, inject, signal, OnInit } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ApiService, Transaction } from '../../services/api.service';

@Component({
  selector: 'app-history',
  standalone: true,
  imports: [FormsModule],
  template: `
    <div class="space-y-6 animate-[fadeIn_0.3s_ease-out]">
      <header class="flex justify-between items-end">
        <div>
          <h1 class="text-3xl font-bold">Transaction History</h1>
          <p class="text-foreground/60 mt-1">View historical transactions for an account.</p>
        </div>
      </header>

      <div class="p-6 bg-card rounded-2xl shadow-sm border border-border">
        <form (ngSubmit)="onSearch()" #searchForm="ngForm" class="flex gap-4 items-end max-w-2xl">
          <div class="flex-1">
            <label class="block text-sm font-medium mb-2">Account ID</label>
            <input 
              type="text" 
              name="accountId"
              [(ngModel)]="accountId"
              required
              class="w-full px-4 py-2 bg-background border border-border rounded-lg focus:ring-2 focus:ring-primary outline-none transition-all"
              placeholder="e.g. acc_12345"
            />
          </div>
          <button 
            type="submit" 
            [disabled]="isLoading() || searchForm.invalid"
            class="px-6 py-2 bg-primary text-primary-foreground font-semibold rounded-lg shadow hover:bg-primary/90 transition-all disabled:opacity-70 h-[42px]">
            @if (isLoading()) {
              Loading...
            } @else {
              Search
            }
          </button>
        </form>

        @if (error()) {
          <div class="mt-6 p-4 bg-danger/10 text-danger border border-danger/20 rounded-xl text-sm">
            {{ error() }}
          </div>
        }

        @if (transactions().length > 0) {
          <div class="mt-8 overflow-x-auto">
            <table class="w-full text-left border-collapse">
              <thead>
                <tr class="border-b border-border text-sm text-foreground/60">
                  <th class="pb-3 font-medium px-4">Date</th>
                  <th class="pb-3 font-medium px-4">Transaction ID</th>
                  <th class="pb-3 font-medium px-4">Type</th>
                  <th class="pb-3 font-medium px-4 text-right">Amount</th>
                  <th class="pb-3 font-medium px-4 text-center">Status</th>
                </tr>
              </thead>
              <tbody>
                @for (tx of transactions(); track tx.id) {
                  <tr class="border-b border-border/50 hover:bg-black/5 dark:hover:bg-white/5 transition-colors group">
                    <td class="py-4 px-4 text-sm">{{ tx.date }}</td>
                    <td class="py-4 px-4 font-mono text-xs text-foreground/70">{{ tx.id }}</td>
                    <td class="py-4 px-4">
                      @if (tx.type === 'CREDIT') {
                        <span class="px-2 py-1 bg-success/10 text-success text-xs rounded-md font-medium">CREDIT</span>
                      } @else {
                        <span class="px-2 py-1 bg-danger/10 text-danger text-xs rounded-md font-medium">DEBIT</span>
                      }
                    </td>
                    <td class="py-4 px-4 text-right font-medium">
                      {{ tx.amount }} <span class="text-xs text-foreground/50">{{ tx.currency }}</span>
                    </td>
                    <td class="py-4 px-4 text-center">
                      <span class="inline-flex items-center space-x-1">
                        <span class="h-2 w-2 rounded-full" [class.bg-success]="tx.status === 'COMPLETED'" [class.bg-warning]="tx.status === 'PENDING'"></span>
                        <span class="text-xs">{{ tx.status }}</span>
                      </span>
                    </td>
                  </tr>
                }
              </tbody>
            </table>
          </div>
        } @else if (!isLoading() && hasSearched()) {
          <div class="mt-12 text-center text-foreground/50 py-12 border-2 border-dashed border-border rounded-xl">
            <p>No transactions found for this account.</p>
          </div>
        }
      </div>
    </div>
  `
})
export class HistoryComponent {
  accountId = '';
  transactions = signal<Transaction[]>([]);
  
  isLoading = signal(false);
  hasSearched = signal(false);
  error = signal('');

  private api = inject(ApiService);

  onSearch() {
    this.isLoading.set(true);
    this.hasSearched.set(true);
    this.error.set('');
    this.transactions.set([]);

    this.api.getTransactions(this.accountId).subscribe({
      next: (res) => {
        this.isLoading.set(false);
        this.transactions.set(res || []);
      },
      error: (err) => {
        this.isLoading.set(false);
        // Display actual error since it hits an authentic missing endpoint
        this.error.set(`Failed to fetch history (Endpoint may not be implemented yet). Status: ${err.status}`);
      }
    });
  }
}
