import { Component, EventEmitter, Input, Output, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ApiService } from '../../services/api.service';

@Component({
  selector: 'app-account-action-modal',
  standalone: true,
  imports: [FormsModule],
  template: `
    @if (isOpen) {
      <div class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50 backdrop-blur-sm animate-[fadeIn_0.2s_ease-out]">
        <div class="bg-card w-full max-w-md rounded-2xl shadow-2xl border border-border overflow-hidden">
          <div class="px-6 py-4 border-b border-border flex justify-between items-center">
            <h2 class="text-xl font-bold">Account Action</h2>
            <button (click)="close.emit()" class="text-foreground/50 hover:text-foreground transition-colors">
              ✕
            </button>
          </div>
          
          <form (ngSubmit)="onSubmit()" #actionForm="ngForm" class="p-6 space-y-5">
            <p class="text-sm text-foreground/70 mb-4">
              You are about to perform an action on account <span class="font-bold">{{ accountId }}</span>. This requires documentation.
            </p>

            <div class="space-y-2">
              <label class="block text-sm font-medium">Action Type</label>
              <select 
                name="actionType"
                [(ngModel)]="actionType"
                required
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all"
              >
                <option value="freeze">Freeze Account</option>
                <option value="unfreeze">Unfreeze Account</option>
                <option value="password-reset">Password Reset</option>
              </select>
            </div>

            <div class="space-y-2">
              <label class="block text-sm font-medium">Reason for Action</label>
              <textarea 
                name="reason"
                [(ngModel)]="reason"
                required
                rows="3"
                [attr.aria-invalid]="actionForm.submitted && !reason ? 'true' : null"
                class="w-full px-4 py-3 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all resize-none"
                placeholder="Provide a detailed reason..."
              ></textarea>
            </div>

            <div class="space-y-2">
              <label class="block text-sm font-medium">Justification Document (PDF, Image)</label>
              <input 
                type="file" 
                (change)="onFileSelected($event)"
                required
                class="w-full px-4 py-2 bg-background border border-border rounded-xl focus:ring-2 focus:ring-primary outline-none transition-all file:mr-4 file:py-2 file:px-4 file:rounded-lg file:border-0 file:bg-primary/10 file:text-primary file:font-semibold hover:file:bg-primary/20"
              />
            </div>

            <div class="flex space-x-3 pt-4">
              <button 
                type="button" 
                (click)="close.emit()"
                class="flex-1 px-4 py-2 bg-card hover:bg-black/5 dark:hover:bg-white/5 border border-border text-foreground font-medium rounded-xl transition-colors">
                Cancel
              </button>
              <button 
                type="submit" 
                [disabled]="isSubmitting() || actionForm.invalid || !selectedFile"
                class="flex-1 px-4 py-2 bg-primary hover:bg-primary/90 text-primary-foreground font-semibold rounded-xl shadow transition-colors disabled:opacity-70 flex justify-center items-center">
                @if (isSubmitting()) {
                  <span>Processing...</span>
                } @else {
                  Confirm Action
                }
              </button>
            </div>
            
            <div aria-live="polite">
              @if (error()) {
                <div class="mt-4 p-3 bg-danger/10 text-danger border border-danger/20 rounded-lg text-sm flex items-start">
                  <span class="mr-2 mt-0.5">⚠️</span>
                  <span>{{ error() }}</span>
                </div>
              }
              @if (successMessage()) {
                <div class="mt-4 p-3 bg-success/10 text-success border border-success/20 rounded-lg text-sm flex items-start">
                  <span class="mr-2 mt-0.5">✅</span>
                  <span>{{ successMessage() }}</span>
                </div>
              }
            </div>
          </form>
        </div>
      </div>
    }
  `
})
export class AccountActionModalComponent {
  @Input() isOpen = false;
  @Input() accountId = '';
  @Output() close = new EventEmitter<void>();

  actionType: 'freeze' | 'unfreeze' | 'password-reset' = 'freeze';
  reason = '';
  selectedFile: File | null = null;

  isSubmitting = signal(false);
  error = signal('');
  successMessage = signal('');

  private api = inject(ApiService);

  onFileSelected(event: any) {
    const file = event.target.files[0];
    if (file) {
      this.selectedFile = file;
    }
  }

  onSubmit() {
    if (!this.selectedFile) {
      this.error.set('A justification document is required.');
      return;
    }
    
    this.isSubmitting.set(true);
    this.error.set('');
    this.successMessage.set('');

    const formData = new FormData();
    formData.append('reason', this.reason);
    formData.append('document', this.selectedFile);

    this.api.submitAccountAction(this.actionType, this.accountId, formData).subscribe({
      next: (res) => {
        this.isSubmitting.set(false);
        this.successMessage.set(`Action '${this.actionType}' completed successfully.`);
        setTimeout(() => {
          this.close.emit();
          // Reset form state if reopened
          this.successMessage.set('');
          this.reason = '';
          this.selectedFile = null;
        }, 2000);
      },
      error: (err) => {
        this.isSubmitting.set(false);
        this.error.set(`Failed to execute action. Endpoint may not be fully implemented. Error: ${err.status}`);
      }
    });
  }
}
