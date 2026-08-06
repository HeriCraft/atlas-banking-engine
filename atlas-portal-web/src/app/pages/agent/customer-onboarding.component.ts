import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ApiService, CustomerOnboardingPayload } from '../../services/api.service';

@Component({
  selector: 'app-customer-onboarding',
  standalone: true,
  imports: [FormsModule],
  template: `
    <div class="space-y-6 animate-[fadeIn_0.3s_ease-out]">
      <header>
        <h1 class="text-3xl font-bold">Customer Onboarding</h1>
        <p class="text-foreground/60 mt-1">Create a new customer profile without exposing password.</p>
      </header>

      <div class="p-6 md:p-8 bg-card rounded-2xl shadow-sm border border-border max-w-3xl">
        <form (ngSubmit)="onSubmit()" #onboardingForm="ngForm" class="space-y-6">
          <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
            <!-- Name -->
            <div class="space-y-2">
              <label class="block text-sm font-medium">Full Name</label>
              <input 
                type="text" 
                name="name"
                [(ngModel)]="payload.name"
                required
                [attr.aria-invalid]="onboardingForm.submitted && !payload.name ? 'true' : null"
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
                placeholder="John Doe"
              />
            </div>
            
            <!-- Email -->
            <div class="space-y-2">
              <label class="block text-sm font-medium">Email Address</label>
              <input 
                type="email" 
                name="email"
                [(ngModel)]="payload.email"
                required
                [attr.aria-invalid]="onboardingForm.submitted && !payload.email ? 'true' : null"
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
                placeholder="john.doe@example.com"
              />
            </div>
          </div>

          <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
            <!-- Phone -->
            <div class="space-y-2">
              <label class="block text-sm font-medium">Phone Number</label>
              <input 
                type="tel" 
                name="phone"
                [(ngModel)]="payload.phone"
                required
                [attr.aria-invalid]="onboardingForm.submitted && !payload.phone ? 'true' : null"
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
                placeholder="+1 555-0123"
              />
            </div>

            <!-- KYC Status -->
            <div class="space-y-2">
              <label class="block text-sm font-medium">KYC Status</label>
              <select 
                name="kyc_status"
                [(ngModel)]="payload.kyc_status"
                required
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
              >
                <option value="PENDING">Pending (Requires Documents)</option>
                <option value="VERIFIED">Verified</option>
              </select>
            </div>
          </div>

          <!-- Notice regarding passwords -->
          <div class="p-4 bg-primary/5 border border-primary/20 rounded-xl flex items-start">
            <span class="text-xl mr-3">ℹ️</span>
            <div>
              <p class="text-sm font-medium text-foreground">Secure Onboarding</p>
              <p class="text-xs text-foreground/70 mt-1">
                The customer will receive an email containing a secure link to verify their identity and set their own password. Do not collect or set passwords on behalf of customers.
              </p>
            </div>
          </div>
          
          <button 
            type="submit" 
            [disabled]="isSubmitting() || onboardingForm.invalid"
            class="w-full md:w-auto px-8 py-3 bg-primary text-primary-foreground font-semibold rounded-xl shadow hover:bg-primary/90 transition-all disabled:opacity-70 flex items-center justify-center mt-6">
            @if (isSubmitting()) {
              <span class="mr-2">Processing...</span>
            } @else {
              Onboard Customer
            }
          </button>

          <div aria-live="polite" class="mt-4">
            @if (result()) {
              <div class="p-4 bg-success/10 text-success border border-success/20 rounded-xl text-sm flex items-center">
                <span class="mr-2">✅</span>
                <span>Customer successfully created! (ID: {{ result() }})</span>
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
export class CustomerOnboardingComponent {
  payload: CustomerOnboardingPayload = {
    name: '',
    email: '',
    phone: '',
    kyc_status: 'PENDING'
  };

  isSubmitting = signal(false);
  result = signal('');
  error = signal('');

  private api = inject(ApiService);

  onSubmit() {
    this.isSubmitting.set(true);
    this.result.set('');
    this.error.set('');

    this.api.onboardCustomer(this.payload).subscribe({
      next: (res) => {
        this.isSubmitting.set(false);
        this.result.set(res.id || 'N/A');
      },
      error: (err) => {
        this.isSubmitting.set(false);
        this.error.set('Failed to onboard customer. Endpoint may not be fully implemented.');
      }
    });
  }
}
