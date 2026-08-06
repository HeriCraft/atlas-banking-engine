import { test, expect } from '@playwright/test';

test.describe('Suite 1: Admin Creates Agent & Agent Onboards Customer', () => {
  test('Admin logs in, creates Agent, Agent logs in and onboards Customer', async ({ page }) => {
    // 1. Admin logs in
    await page.goto('/login');
    // Mock Admin Login
    await page.route('**/v1/auth/login', async route => {
      // Handle CORS preflight
      if (route.request().method() === 'OPTIONS') {
        return route.fulfill({ status: 200, headers: { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Methods': '*', 'Access-Control-Allow-Headers': '*' } });
      }
      return route.fulfill({
        status: 200,
        headers: { 'Access-Control-Allow-Origin': '*' },
        contentType: 'application/json',
        body: JSON.stringify({
          accessToken: 'mock_admin_token',
          refreshToken: 'mock_admin_refresh',
          user: { id: 'admin_id', username: 'admin', roles: ['ROLE_ADMIN'] }
        })
      });
    });

    await page.fill('input[name="username"]', 'admin');
    await page.fill('input[name="password"]', 'adminpass');
    await page.click('button[type="submit"]');

    // Wait for Admin dashboard
    await expect(page).toHaveURL(/.*\/admin\/dashboard/);
    await expect(page.locator('main h1')).toHaveText('Dashboard');

    // Mock Create Agent
    await page.route('**/v1/agents', async route => {
      if (route.request().method() === 'OPTIONS') {
        return route.fulfill({ status: 200, headers: { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Methods': '*', 'Access-Control-Allow-Headers': '*' } });
      }
      return route.fulfill({ status: 200, headers: { 'Access-Control-Allow-Origin': '*' }, contentType: 'application/json', body: JSON.stringify({ status: 'success' }) });
    });

    // 2. Admin creates Agent
    await page.fill('input[name="agentUsername"]', 'new_agent_1');
    await page.fill('input[name="agentEmail"]', 'agent1@atlas.com');
    await page.click('button:has-text("Create Agent")');

    // Verify success message
    await expect(page.locator('text=Agent created successfully!')).toBeVisible({ timeout: 10000 });

    // 3. Admin logs out (Simulate logout by clearing local storage and going to login)
    await page.evaluate(() => {
      localStorage.clear();
    });
    await page.goto('/login');

    // 4. Agent logs in
    await page.fill('input[name="username"]', 'new_agent_1');
    await page.fill('input[name="password"]', 'agentpass');
    // We intercept the login to mock an AGENT role response since we are testing frontend flow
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
          user: { id: 'agent_id', username: 'new_agent_1', roles: ['ROLE_AGENT'] }
        })
      });
    });
    await page.click('button[type="submit"]');

    // Agent dashboard / redirect
    await expect(page).toHaveURL(/.*\/admin\/dashboard/);

    // 5. Agent navigates to Onboarding
    await page.click('a[href="/onboarding"]');
    await expect(page).toHaveURL(/.*\/onboarding/);
    await expect(page.locator('main h1')).toHaveText('Customer Onboarding');

    // 6. Agent onboards Customer
    await page.fill('input[name="name"]', 'John Customer');
    await page.fill('input[name="email"]', 'john@customer.com');
    await page.fill('input[name="phone"]', '+15550000');
    await page.selectOption('select[name="kyc_status"]', 'VERIFIED');
    
    // Mock the onboarding API
    await page.route('**/v1/customers/onboard', async route => {
      if (route.request().method() === 'OPTIONS') {
        return route.fulfill({ status: 200, headers: { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Methods': '*', 'Access-Control-Allow-Headers': '*' } });
      }
      return route.fulfill({
        status: 200,
        headers: { 'Access-Control-Allow-Origin': '*' },
        contentType: 'application/json',
        body: JSON.stringify({ id: 'cust_12345' })
      });
    });

    await page.click('button:has-text("Onboard Customer")');

    // 7. Verify credentials email trigger / success message
    await expect(page.locator('text=Customer successfully created! (ID: cust_12345)')).toBeVisible();
    await expect(page.locator('text=secure link to verify their identity')).toBeVisible();
  });
});
