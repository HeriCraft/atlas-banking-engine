import { Injectable, inject } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { Observable } from 'rxjs';

export interface CreateAccountPayload {
  owner_id: string;
  currency: string;
  account_type?: string;
}

export interface CreateAccountResponse {
  account_id: string;
  status: string;
}

export interface ExecuteTransferPayload {
  debit_account_id: string;
  credit_account_id: string;
  amount: string;
  currency: string;
}

export interface ExecuteTransferResponse {
  transfer_id: string;
  status: string;
}

// Future endpoints
export interface Transaction {
  id: string;
  date: string;
  amount: string;
  currency: string;
  status: string;
  type: 'DEBIT' | 'CREDIT';
}

export interface CustomerOnboardingPayload {
  name: string;
  email: string;
  phone: string;
  kyc_status: string;
}

@Injectable({
  providedIn: 'root'
})
export class ApiService {
  private http = inject(HttpClient);
  // Default port for atlas-gateway-api
  private baseUrl = 'http://localhost:8080/v1';

  // Authentic login - currently hitting a non-existent endpoint but will work when added.
  login(credentials: any): Observable<any> {
    return this.http.post(`${this.baseUrl}/auth/login`, credentials);
  }

  createAccount(payload: CreateAccountPayload): Observable<CreateAccountResponse> {
    return this.http.post<CreateAccountResponse>(`${this.baseUrl}/accounts`, payload);
  }

  executeTransfer(payload: ExecuteTransferPayload): Observable<ExecuteTransferResponse> {
    return this.http.post<ExecuteTransferResponse>(`${this.baseUrl}/transfers`, payload);
  }

  getTransactions(accountId: string): Observable<Transaction[]> {
    return this.http.get<Transaction[]>(`${this.baseUrl}/accounts/${accountId}/transactions`);
  }

  getAuditTrail(): Observable<any[]> {
    return this.http.get<any[]>(`${this.baseUrl}/audit`);
  }

  onboardCustomer(payload: CustomerOnboardingPayload): Observable<any> {
    return this.http.post(`${this.baseUrl}/customers/onboard`, payload);
  }

  submitAccountAction(actionType: 'freeze' | 'unfreeze' | 'password-reset', accountId: string, formData: FormData): Observable<any> {
    if (actionType === 'password-reset') {
      return this.http.post(`${this.baseUrl}/auth/password-reset`, formData);
    } else {
      return this.http.post(`${this.baseUrl}/accounts/${accountId}/${actionType}`, formData);
    }
  }

  getCustomerLedger(accountId: string): Observable<any> {
    return this.http.get(`${this.baseUrl}/accounts/${accountId}`);
  }

  createAgent(payload: { username: string, email: string }): Observable<any> {
    return this.http.post(`${this.baseUrl}/agents`, payload);
  }
}
