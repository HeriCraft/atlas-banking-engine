import { Component, inject, signal, OnInit } from '@angular/core';
import { ApiService } from '../../services/api.service';

@Component({
  selector: 'app-audit',
  standalone: true,
  template: `
    <div class="space-y-6 animate-[fadeIn_0.3s_ease-out]">
      <header>
        <h1 class="text-3xl font-bold">Audit Trail</h1>
        <p class="text-foreground/60 mt-1">Review system logs and user activity.</p>
      </header>

      <div class="p-6 bg-card rounded-2xl shadow-sm border border-border">
        <div class="flex justify-between items-center mb-6">
          <h2 class="text-lg font-semibold">Recent Activity</h2>
          <button 
            (click)="loadAuditLogs()"
            [disabled]="isLoading()"
            class="px-4 py-2 bg-primary/10 text-primary hover:bg-primary/20 rounded-lg text-sm font-medium transition-colors disabled:opacity-50">
            Refresh Logs
          </button>
        </div>

        @if (error()) {
          <div class="p-4 bg-danger/10 text-danger border border-danger/20 rounded-xl text-sm mb-6">
            {{ error() }}
          </div>
        }

        @if (isLoading()) {
          <div class="py-12 flex justify-center">
            <svg class="animate-spin h-8 w-8 text-primary" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
            </svg>
          </div>
        } @else if (logs().length > 0) {
          <div class="space-y-4 relative before:absolute before:inset-0 before:ml-5 before:-translate-x-px md:before:mx-auto md:before:translate-x-0 before:h-full before:w-0.5 before:bg-gradient-to-b before:from-transparent before:via-border before:to-transparent">
            @for (log of logs(); track log.id) {
              <div class="relative flex items-center justify-between md:justify-normal md:odd:flex-row-reverse group is-active">
                <!-- Icon -->
                <div class="flex items-center justify-center w-10 h-10 rounded-full border-4 border-background bg-card text-foreground shadow shrink-0 md:order-1 md:group-odd:-translate-x-1/2 md:group-even:translate-x-1/2">
                  <span class="text-xs">🔒</span>
                </div>
                <!-- Card -->
                <div class="w-[calc(100%-4rem)] md:w-[calc(50%-2.5rem)] p-4 rounded-xl border border-border bg-card shadow-sm">
                  <div class="flex items-center justify-between space-x-2 mb-1">
                    <div class="font-bold text-foreground">{{ log.action }}</div>
                    <time class="text-xs font-medium text-foreground/50">{{ log.timestamp }}</time>
                  </div>
                  <div class="text-sm text-foreground/70">{{ log.details }}</div>
                </div>
              </div>
            }
          </div>
        } @else if (!isLoading() && !error()) {
          <div class="text-center text-foreground/50 py-12 border-2 border-dashed border-border rounded-xl">
            <p>No audit logs found.</p>
          </div>
        }
      </div>
    </div>
  `
})
export class AuditComponent implements OnInit {
  logs = signal<any[]>([]);
  isLoading = signal(true);
  error = signal('');

  private api = inject(ApiService);

  ngOnInit() {
    this.loadAuditLogs();
  }

  loadAuditLogs() {
    this.isLoading.set(true);
    this.error.set('');
    
    this.api.getAuditTrail().subscribe({
      next: (res) => {
        this.isLoading.set(false);
        this.logs.set(res || []);
      },
      error: (err) => {
        this.isLoading.set(false);
        this.error.set(`Failed to fetch audit trail (Endpoint may not be implemented yet). Status: ${err.status}`);
      }
    });
  }
}
