import { test, expect } from '@playwright/test';

test.describe('Authentication Lifecycle', () => {
  test('should login successfully with valid credentials', async ({ page }) => {
    // Navigate to login page
    await page.goto('/login');

    // Verify page content
    await expect(page.locator('h1')).toContainText('Atlas Portal');

    // Fill in credentials
    await page.fill('input[name="username"]', 'admin');
    await page.fill('input[name="password"]', 'password123');

    // Submit form
    await page.click('button[type="submit"]');

    // Verify navigation to dashboard
    await expect(page).toHaveURL(/.*\/dashboard/);

    // Verify token is in localStorage (or check if a protected API call passes, depending on app logic)
    const token = await page.evaluate(() => localStorage.getItem('accessToken'));
    expect(token).toBeTruthy();
  });

  test('should fail login with invalid credentials', async ({ page }) => {
    await page.goto('/login');

    await page.fill('input[name="username"]', 'admin');
    await page.fill('input[name="password"]', 'wrongpass');

    await page.click('button[type="submit"]');

    // The error message should appear
    const errorLocator = page.locator('.bg-danger\\/10');
    await expect(errorLocator).toBeVisible();
    await expect(errorLocator).toContainText('Authentication failed');
    
    // Check aria-invalid is applied when form submitted with errors (though our simple setup may just show server error)
  });
});
