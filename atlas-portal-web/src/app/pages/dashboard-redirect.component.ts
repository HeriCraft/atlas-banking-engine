import { Component, inject, OnInit } from '@angular/core';
import { Router } from '@angular/router';
import { AuthService } from '../services/auth.service';

@Component({
  selector: 'app-dashboard-redirect',
  standalone: true,
  template: `
    <div class="h-full flex items-center justify-center">
      <div class="animate-spin h-8 w-8 text-primary border-4 border-current border-r-transparent rounded-full"></div>
    </div>
  `
})
export class DashboardRedirectComponent implements OnInit {
  private router = inject(Router);
  private auth = inject(AuthService);

  ngOnInit() {
    if (this.auth.hasRole('CUSTOMER')) {
      this.router.navigate(['/customer/dashboard'], { replaceUrl: true });
    } else {
      this.router.navigate(['/admin/dashboard'], { replaceUrl: true });
    }
  }
}
