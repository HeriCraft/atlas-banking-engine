import { test, expect } from '@playwright/test';

test.describe('Suite 3: Customer Self-Transfer Validation', () => {
  test('Customer performs valid transfer then attempts self-transfer and sees error', async ({ page }) => {
    // 1. Customer logs in
    await page.goto('/login');
    
    // Mock login for Customer
    await page.route('**/v1/auth/login', async route => {
      if (route.request().method() === 'OPTIONS') {
        return route.fulfill({ status: 200, headers: { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Methods': '*', 'Access-Control-Allow-Headers': '*' } });
      }
      return route.fulfill({
        status: 200,
        headers: { 'Access-Control-Allow-Origin': '*' },
        contentType: 'application/json',
        body: JSON.stringify({
          accessToken: 'mock_customer_token',
          refreshToken: 'mock_customer_refresh',
          user: { id: 'cust_1', username: 'customer', roles: ['ROLE_CUSTOMER'] }
        })
      });
    });

    await page.fill('input[name="username"]', 'customer');
    await page.fill('input[name="password"]', 'password');
    await page.click('button[type="submit"]');

    // Customer gets redirected to customer dashboard
    await expect(page).toHaveURL(/.*\/customer\/dashboard/);

    // 2. Navigate to Transfers
    await page.click('a[href="/transfers"]');
    await expect(page).toHaveURL(/.*\/transfers/);

    // 3. Valid Transfer
    await page.fill('input[name="debit_account_id"]', 'my_account_1');
    await page.fill('input[name="credit_account_id"]', 'friend_account_2');
    await page.fill('input[name="amount"]', '100');
    
    await page.route('**/v1/transfers', async route => {
      if (route.request().method() === 'OPTIONS') {
        return route.fulfill({ status: 200, headers: { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Methods': '*', 'Access-Control-Allow-Headers': '*' } });
      }
      return route.fulfill({
        status: 200,
        headers: { 'Access-Control-Allow-Origin': '*' },
        contentType: 'application/json',
        body: JSON.stringify({ transfer_id: 'tx_valid_789', status: 'SUCCESS' })
      });
    });

    await page.click('button:has-text("Execute Transfer")');
    await expect(page.locator('text=Transaction ID: tx_valid_789')).toBeVisible();

    // 4. Attempt Self-Transfer
    await page.fill('input[name="credit_account_id"]', 'my_account_1'); // same as debit
    await page.fill('input[name="amount"]', '50');
    
    await page.click('button:has-text("Execute Transfer")');

    // 5. Verify Error Message Display
    await expect(page.locator('text=Cannot transfer to the same account.')).toBeVisible();
  });
});
