import { test, expect } from '@playwright/test';

test.describe('Suite 2: Agent attempts to freeze Customer Account', () => {
  test('UI validation blocks freeze action without justification document', async ({ page }) => {
    // 1. Agent logs in
    await page.goto('/login');
    
    // Mock login for Agent
    await page.route('**/v1/auth/login', async route => {
      if (route.request().method() === 'OPTIONS') {
        return route.fulfill({ status: 200, headers: { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Methods': '*', 'Access-Control-Allow-Headers': '*' } });
      }
      return route.fulfill({
        status: 200,
        headers: { 'Access-Control-Allow-Origin': '*' },
        contentType: 'application/json',
        body: JSON.stringify({
          accessToken: 'mock_agent_token',
          refreshToken: 'mock_agent_refresh',
          user: { id: 'agent_id', username: 'agent', roles: ['ROLE_AGENT'] }
        })
      });
    });

    await page.fill('input[name="username"]', 'agent');
    await page.fill('input[name="password"]', 'password');
    await page.click('button[type="submit"]');

    // Wait for Dashboard
    await expect(page).toHaveURL(/.*\/admin\/dashboard/);

    // 2. Open Account Action Modal
    await page.fill('input[placeholder="Enter Account ID"]', 'acc_freeze_123');
    await page.click('button:has-text("Execute Action...")');

    // Verify modal is open
    await expect(page.locator('h2:has-text("Account Action")')).toBeVisible();

    // 3. Fill details but DO NOT attach file
    await page.selectOption('select[name="actionType"]', 'freeze');
    await page.fill('textarea[name="reason"]', 'Suspicious activity detected.');

    // 4. Verify submit button is disabled
    const submitBtn = page.locator('button:has-text("Confirm Action")');
    await expect(submitBtn).toBeDisabled();

    // 5. Attempt to click submit just in case (should not do anything if disabled, but Playwright handles this by throwing if forced, or doing nothing)
    // We can also verify the validation error text or required attribute on file input
    const fileInput = page.locator('input[type="file"]');
    // Ensure it's required
    const isRequired = await fileInput.evaluate(el => (el as HTMLInputElement).required);
    expect(isRequired).toBe(true);
  });
});
