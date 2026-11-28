import { expect, test } from '@playwright/test';

test('shows the honest empty state and navigates to unimplemented sections', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('locale', 'en'));
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Overview' })).toBeVisible();
  await expect(page.getByText('LinuxReady Suite has not collected information about this device.')).toBeVisible();
  await page.getByRole('link', { name: /Discover/ }).click();
  await expect(page.getByRole('heading', { name: 'Discover' })).toBeVisible();
  await expect(page.getByText('Module unavailable')).toBeVisible();
});
