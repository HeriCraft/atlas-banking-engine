import { test, expect } from '@playwright/test';

test.describe('P2P Transfer Flow', () => {
  // We need to be logged in before testing transfers
  test.beforeEach(async ({ page }) => {
    await page.goto('/login');
    await page.fill('input[name="username"]', 'admin');
    await page.fill('input[name="password"]', 'password123');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/.*\/dashboard/);
  });

  test('should submit transfer successfully and lock button', async ({ page }) => {
    // Navigate to transfers page
    await page.goto('/transfers');

    // Fill transfer details
    await page.fill('input[name="debit_account_id"]', 'acc_123');
    await page.fill('input[name="credit_account_id"]', 'acc_456');
    await page.fill('input[name="amount"]', '50.00');
    await page.selectOption('select[name="currency"]', 'USD');

    // Submit form
    const submitBtn = page.locator('button[type="submit"]');
    
    // Listen to network request to ensure idempotency key is sent
    const requestPromise = page.waitForRequest(
      request => request.url().includes('/transfers') && request.method() === 'POST'
    );
    
    await submitBtn.click();
    
    // Check that button becomes disabled (locked) while executing
    await expect(submitBtn).toBeDisabled();
    await expect(submitBtn).toContainText('Processing...');

    // Wait for the request and verify idempotency key header
    const request = await requestPromise;
    const headers = request.headers();
    expect(headers['x-idempotency-key']).toBeTruthy(); // Ensure uuid is attached
    
    // Verify success message
    const successMsg = page.locator('.bg-success\\/10');
    await expect(successMsg).toBeVisible();
    await expect(successMsg).toContainText('Transfer completed successfully');
    
    // Check aria-live region is working (polite)
    await expect(page.locator('[aria-live="polite"]')).toBeVisible();
  });
});
