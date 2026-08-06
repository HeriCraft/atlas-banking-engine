import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ApiService, ExecuteTransferPayload } from '../../services/api.service';

@Component({
  selector: 'app-transfers',
  standalone: true,
  imports: [FormsModule],
  template: `
    <div class="space-y-6 animate-[fadeIn_0.3s_ease-out]">
      <header>
        <h1 class="text-3xl font-bold">Transfer Execution</h1>
        <p class="text-foreground/60 mt-1">Execute money transfers between accounts.</p>
      </header>

      <div class="max-w-3xl p-6 md:p-8 bg-card rounded-2xl shadow-sm border border-border">
        <div class="mb-8">
          <div class="flex items-center space-x-4">
            <div class="h-12 w-12 rounded-full bg-primary/10 flex items-center justify-center text-primary text-xl">
              💸
            </div>
            <div>
              <h2 class="text-xl font-bold">New Transfer</h2>
              <p class="text-sm text-foreground/60">Fill in the details below to initiate a transfer.</p>
            </div>
          </div>
        </div>

        <form (ngSubmit)="onExecuteTransfer()" #transferForm="ngForm" class="space-y-6">
          <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
            <div class="space-y-2">
              <label class="block text-sm font-medium">Debit Account ID (Sender)</label>
              <input 
                type="text" 
                name="debit_account_id"
                [(ngModel)]="transfer.debit_account_id"
                required
                [attr.aria-invalid]="transferForm.submitted && !transfer.debit_account_id ? 'true' : null"
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
                placeholder="acc_sender_123"
              />
            </div>
            <div class="space-y-2">
              <label class="block text-sm font-medium">Credit Account ID (Receiver)</label>
              <input 
                type="text" 
                name="credit_account_id"
                [(ngModel)]="transfer.credit_account_id"
                required
                [attr.aria-invalid]="transferForm.submitted && !transfer.credit_account_id ? 'true' : null"
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
                placeholder="acc_receiver_456"
              />
            </div>
          </div>

          <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
            <div class="space-y-2">
              <label class="block text-sm font-medium">Amount</label>
              <div class="relative">
                <span class="absolute inset-y-0 left-0 pl-4 flex items-center text-foreground/50">$</span>
                  <input 
                    type="number" 
                    name="amount"
                    [(ngModel)]="transfer.amount"
                    required
                    min="0.01"
                    step="0.01"
                    [attr.aria-invalid]="transferForm.submitted && (!transfer.amount || +transfer.amount <= 0) ? 'true' : null"
                    class="w-full pl-8 pr-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
                    placeholder="100.00"
                  />
              </div>
            </div>
            <div class="space-y-2">
              <label class="block text-sm font-medium">Currency</label>
              <select 
                name="currency"
                [(ngModel)]="transfer.currency"
                required
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
              >
                <option value="USD">USD</option>
                <option value="EUR">EUR</option>
                <option value="GBP">GBP</option>
              </select>
            </div>
          </div>
          
          <button 
            type="submit" 
            [disabled]="isExecuting() || transferForm.invalid"
            class="w-full md:w-auto px-8 py-3 bg-primary text-primary-foreground font-semibold rounded-xl shadow hover:bg-primary/90 transition-all disabled:opacity-70 flex items-center justify-center mt-6">
            @if (isExecuting()) {
              <span class="mr-2">Processing...</span>
            } @else {
              Execute Transfer
            }
          </button>

          <div aria-live="polite" class="mt-4">
            @if (result()) {
              <div class="p-4 bg-success/10 text-success border border-success/20 rounded-xl text-sm flex items-center">
                <span class="mr-2">✅</span>
                <span>Transfer completed successfully! Transaction ID: {{ result() }}</span>
              </div>
            }
            @if (error()) {
              <div class="p-4 bg-danger/10 text-danger border border-danger/20 rounded-xl text-sm flex items-center">
                <span class="mr-2">⚠️</span>
                <span>{{ error() }}</span>
              </div>
            }
          </div>
        </form>
      </div>
    </div>
  `
})
export class TransfersComponent {
  transfer: ExecuteTransferPayload = {
    debit_account_id: '',
    credit_account_id: '',
    amount: '',
    currency: 'USD'
  };

  isExecuting = signal(false);
  result = signal('');
  error = signal('');

  private api = inject(ApiService);

  onExecuteTransfer() {
    this.isExecuting.set(true);
    this.result.set('');
    this.error.set('');

    if (this.transfer.debit_account_id === this.transfer.credit_account_id) {
      this.error.set('Cannot transfer to the same account.');
      this.isExecuting.set(false);
      return;
    }

    this.api.executeTransfer(this.transfer).subscribe({
      next: (res) => {
        this.isExecuting.set(false);
        this.result.set(res.transfer_id);
      },
      error: (err) => {
        this.isExecuting.set(false);
        this.error.set('Failed to execute transfer. Please verify account balances and IDs.');
      }
    });
  }
}
