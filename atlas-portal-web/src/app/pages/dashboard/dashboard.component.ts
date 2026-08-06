import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ApiService, CreateAccountPayload } from '../../services/api.service';
import { AuthService } from '../../services/auth.service';
import { AccountActionModalComponent } from '../../components/account-action-modal/account-action-modal.component';

@Component({
  selector: 'app-dashboard',
  standalone: true,
  imports: [FormsModule, AccountActionModalComponent],
  template: `
    <div class="space-y-6 animate-[fadeIn_0.3s_ease-out]">
      <header>
        <h1 class="text-3xl font-bold">Dashboard</h1>
        <p class="text-foreground/60 mt-1">Manage accounts and view overall platform status.</p>
      </header>

      <!-- Stats Grid -->
      <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
        <div class="p-6 bg-card rounded-2xl shadow-sm border border-border">
          <div class="text-sm font-medium text-foreground/60">Total Accounts</div>
          <div class="text-3xl font-bold mt-2">1,248</div>
          <div class="text-success text-sm mt-2 flex items-center">
            <span>↑ 12% from last month</span>
          </div>
        </div>
        <div class="p-6 bg-card rounded-2xl shadow-sm border border-border">
          <div class="text-sm font-medium text-foreground/60">Active Transfers</div>
          <div class="text-3xl font-bold mt-2">432</div>
          <div class="text-success text-sm mt-2 flex items-center">
            <span>↑ 5% from last month</span>
          </div>
        </div>
        <div class="p-6 bg-card rounded-2xl shadow-sm border border-border">
          <div class="text-sm font-medium text-foreground/60">System Health</div>
          <div class="text-3xl font-bold mt-2 text-success">99.9%</div>
          <div class="text-foreground/60 text-sm mt-2 flex items-center">
            <span>All systems operational</span>
          </div>
        </div>
      </div>

      <!-- Quick Action: Create Account -->
      <div class="mt-8 p-6 bg-card rounded-2xl shadow-sm border border-border max-w-2xl">
        <h2 class="text-xl font-bold mb-4">Create New Account</h2>
        <form (ngSubmit)="onCreateAccount()" #accountForm="ngForm" class="space-y-4">
          <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div>
              <label class="block text-sm font-medium mb-2">Owner ID / Tenant ID</label>
              <input 
                type="text" 
                name="owner_id"
                [(ngModel)]="newAccount.owner_id"
                required
                class="w-full px-4 py-2 bg-background border border-border rounded-lg focus:ring-2 focus:ring-primary outline-none transition-all"
                placeholder="tenant_123"
              />
            </div>
            <div>
              <label class="block text-sm font-medium mb-2">Currency</label>
              <select 
                name="currency"
                [(ngModel)]="newAccount.currency"
                required
                class="w-full px-4 py-2 bg-background border border-border rounded-lg focus:ring-2 focus:ring-primary outline-none transition-all"
              >
                <option value="USD">USD - US Dollar</option>
                <option value="EUR">EUR - Euro</option>
                <option value="GBP">GBP - British Pound</option>
              </select>
            </div>
          </div>
          
          <button 
            type="submit" 
            [disabled]="isCreating() || accountForm.invalid"
            class="px-6 py-2 bg-primary text-primary-foreground font-semibold rounded-lg shadow hover:bg-primary/90 transition-all disabled:opacity-70 flex items-center">
            @if (isCreating()) {
              <span class="mr-2">Creating...</span>
            } @else {
              Create Account
            }
          </button>

          @if (result()) {
            <div class="mt-4 p-3 bg-success/10 text-success border border-success/20 rounded-lg text-sm flex items-center">
              <span>Account created successfully! ID: {{ result() }}</span>
            </div>
          }
          @if (error()) {
            <div class="mt-4 p-3 bg-danger/10 text-danger border border-danger/20 rounded-lg text-sm">
              {{ error() }}
            </div>
          }
        </form>
      <!-- Agent Actions -->
      <div class="mt-8 p-6 bg-card rounded-2xl shadow-sm border border-border max-w-2xl">
        <h2 class="text-xl font-bold mb-4">Account Administration</h2>
        <p class="text-sm text-foreground/70 mb-4">
          Perform administrative actions such as freezing accounts or resetting passwords.
        </p>
        
        <div class="flex gap-4 items-end">
          <div class="flex-1">
            <label class="block text-sm font-medium mb-2">Target Account ID</label>
            <input 
              type="text" 
              [(ngModel)]="targetAccountId"
              class="w-full px-4 py-2 bg-background border border-border rounded-lg focus:ring-2 focus:ring-primary outline-none transition-all"
              placeholder="Enter Account ID"
            />
          </div>
          <button 
            (click)="openActionModal()"
            [disabled]="!targetAccountId"
            class="px-6 py-2 bg-danger/10 text-danger hover:bg-danger/20 font-semibold rounded-lg shadow-sm transition-all disabled:opacity-50 border border-danger/20 h-[42px]">
            Execute Action...
          </button>
        </div>
      </div>
      
      <!-- Create Agent (Admin Only) -->
      @if (auth.hasRole('ADMIN') || auth.hasRole('SUPERADMIN')) {
        <div class="mt-8 p-6 bg-card rounded-2xl shadow-sm border border-border max-w-2xl">
          <h2 class="text-xl font-bold mb-4">Create Agent Account</h2>
          <p class="text-sm text-foreground/70 mb-4">
            Provision a new Agent account to assist with customer onboarding and administration.
          </p>
          <form (ngSubmit)="onCreateAgent()" #agentForm="ngForm" class="space-y-4">
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
              <div>
                <label class="block text-sm font-medium mb-2">Agent Username</label>
                <input 
                  type="text" 
                  name="agentUsername"
                  [(ngModel)]="newAgent.username"
                  required
                  class="w-full px-4 py-2 bg-background border border-border rounded-lg focus:ring-2 focus:ring-primary outline-none transition-all"
                  placeholder="agent_smith"
                />
              </div>
              <div>
                <label class="block text-sm font-medium mb-2">Agent Email</label>
                <input 
                  type="email" 
                  name="agentEmail"
                  [(ngModel)]="newAgent.email"
                  required
                  class="w-full px-4 py-2 bg-background border border-border rounded-lg focus:ring-2 focus:ring-primary outline-none transition-all"
                  placeholder="agent@atlas.com"
                />
              </div>
            </div>
            
            <button 
              type="submit" 
              [disabled]="isCreatingAgent() || agentForm.invalid"
              class="px-6 py-2 bg-indigo-600 text-white font-semibold rounded-lg shadow hover:bg-indigo-700 transition-all disabled:opacity-70 flex items-center mt-4">
              @if (isCreatingAgent()) {
                <span class="mr-2">Creating...</span>
              } @else {
                Create Agent
              }
            </button>

            @if (agentResult()) {
              <div class="mt-4 p-3 bg-success/10 text-success border border-success/20 rounded-lg text-sm flex items-center">
                <span>Agent created successfully! Initial password sent to email.</span>
              </div>
            }
            @if (agentError()) {
              <div class="mt-4 p-3 bg-danger/10 text-danger border border-danger/20 rounded-lg text-sm">
                {{ agentError() }}
              </div>
            }
          </form>
        </div>
      }
    </div>

    <!-- The Modal -->
    <app-account-action-modal 
      [isOpen]="isModalOpen()" 
      [accountId]="targetAccountId"
      (close)="isModalOpen.set(false)">
    </app-account-action-modal>
  `
})
export class DashboardComponent {
  newAccount: CreateAccountPayload = {
    owner_id: '',
    currency: 'USD'
  };

  isCreating = signal(false);
  result = signal('');
  error = signal('');

  targetAccountId = '';
  isModalOpen = signal(false);

  newAgent = { username: '', email: '' };
  isCreatingAgent = signal(false);
  agentResult = signal('');
  agentError = signal('');

  private api = inject(ApiService);
  auth = inject(AuthService);

  openActionModal() {
    if (this.targetAccountId) {
      this.isModalOpen.set(true);
    }
  }

  onCreateAccount() {
    this.isCreating.set(true);
    this.result.set('');
    this.error.set('');

    this.api.createAccount(this.newAccount).subscribe({
      next: (res) => {
        this.isCreating.set(false);
        this.result.set(res.account_id);
      },
      error: (err) => {
        this.isCreating.set(false);
        this.error.set('Failed to create account. Please ensure the Gateway is running.');
      }
    });
  }

  onCreateAgent() {
    this.isCreatingAgent.set(true);
    this.agentResult.set('');
    this.agentError.set('');

    this.api.createAgent(this.newAgent).subscribe({
      next: (res) => {
        this.isCreatingAgent.set(false);
        this.agentResult.set('Success');
        this.newAgent = { username: '', email: '' };
      },
      error: (err) => {
        this.isCreatingAgent.set(false);
        this.agentError.set('Failed to create agent. Endpoint may not be fully implemented.');
      }
    });
  }
}
