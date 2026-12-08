from playwright.sync_api import sync_playwright
from pathlib import Path
p=Path(__file__).resolve().parents[1]; screenshots=p/'design/screenshots'
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=__import__('os').environ.get('CHROMIUM_PATH') or None,args=['--no-sandbox']);page=b.new_page(viewport={'width':1440,'height':900},device_scale_factor=1);errors=[];page.on('pageerror',lambda e: errors.append(str(e)))
 proto=p/'design/prototype'; html=(proto/'index.html').read_text().replace('<link rel="stylesheet" href="style.css">','<style>'+ (proto/'style.css').read_text()+'</style>').replace('<script defer src="app.js"></script>',''); page.set_content(html); page.add_script_tag(content=(proto/'app.js').read_text());page.wait_for_selector('h1');page.screenshot(path=str(screenshots/'dashboard-light.png'))
 page.locator('#theme').click();page.screenshot(path=str(screenshots/'dashboard-dark.png'));page.locator('#theme').click()
 names=['dashboard','finance','accounts','cards','investments','assets','loans','housing','tasks','calendar','subscriptions','tax','vehicles','health','settings']
 for k in names:
  page.locator(f'#nav [data-page="{k}"]').click();assert page.locator('h1').is_visible(),k
  if k not in ('dashboard',):page.screenshot(path=str(screenshots/(k+'.png')))
 page.locator('#nav [data-page="accounts"]').click();page.locator('#filter').fill('工资');assert page.locator('#tableRows tr').count()==1;assert '工资' in page.locator('#tableRows').inner_text();page.locator('#filter').fill('');page.locator('[data-add=accounts]').click();
 for i,v in enumerate(['验收账户','现金','CNY','¥100','正常']):page.locator('#f'+str(i)).fill(v)
 page.locator('button[value=save]').click();assert '验收账户' in page.locator('#tableRows').inner_text();page.locator('[data-edit="accounts:0"]').click();page.locator('#f0').fill('修改验收账户');page.locator('button[value=save]').click();assert '修改验收账户' in page.locator('#tableRows').inner_text()
 page.locator('#nav [data-page="tasks"]').click();page.locator('[data-task="1"]').check();assert page.locator('[data-task="1"]').is_checked();page.locator('#nav [data-page="calendar"]').click();page.locator('[data-month="1"]').click();assert '2027年 1月' in page.locator('.panel-head h3').inner_text();page.locator('[data-month="-1"]').click();assert '2026年 12月' in page.locator('.panel-head h3').inner_text()
 page.locator('#globalSearch').click();page.locator('#searchInput').fill('投资');page.locator('[data-search-page=investments]').click();assert page.locator('h1').inner_text()=='投资管理';page.locator('#collapse').click();assert 'collapsed' in page.locator('body').get_attribute('class');page.locator('#collapse').click()
 page.locator('#nav [data-page="settings"]').click();page.locator('[data-reset]').click();page.locator('button[value=save]').click();page.locator('#nav [data-page="accounts"]').click();assert '验收账户' not in page.locator('#tableRows').inner_text();
 with page.expect_download() as dl:page.locator('[data-export=accounts]').click()
 assert dl.value.suggested_filename=='accounts-demo.csv'
 page.locator('#nav [data-page="dashboard"]').click();page.set_viewport_size({'width':1280,'height':800});page.screenshot(path=str(screenshots/'dashboard-1280x800.png'));assert not errors,errors
 print('PASS: 15 pages, theme, screenshots, filter, create/edit, task, calendar, search, collapse, reset, CSV; no page errors')
 b.close()
