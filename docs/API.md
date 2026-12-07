# SMS panel services: API reference

Generated from the irnoti API reference. Every call is a thin wrapper over one HTTP endpoint (`https://api.irnoti.com/v1` + path). *Scope* is the API-key scope the call needs; *sandbox* means an `irn_test_…` key works.

## sms

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.sms().sos(json!({…})).await` | `POST /sms/sos` | `sms.send` | — | ارسال تضمین‌شده (SOS) |
| `irnoti.sms().send(json!({…})).await` | `POST /sms/send` | `sms.send` | yes | ارسال پیامک |
| `irnoti.sms().quote(json!({…})).await` | `POST /sms/quote` | `sms.read` | yes | برآورد هزینه |
| `irnoti.sms().pattern(json!({…})).await` | `POST /sms/pattern` | `sms.send` | yes | ارسال پترن (قالب) |
| `irnoti.sms().list_messages(json!({…})).await` | `GET /sms/messages` | `sms.read` | yes | فهرست پیام‌ها |
| `irnoti.sms().get_message("id").await` | `GET /sms/messages/{id}` | `sms.read` | yes | جزئیات یک پیام |
| `irnoti.sms().list_lines().await` | `GET /sms/lines` | `sms.read` | — | خطوط من |
| `irnoti.sms().scheduled().await` | `GET /sms/scheduled` | `sms.read` | — | ارسال‌های زمان‌بندی‌شده و تدریجی |
| `irnoti.sms().cancel_batch("id").await` | `POST /sms/batches/{id}/cancel` | `sms.send` | — | لغو دستهٔ زمان‌بندی‌شده |
| `irnoti.sms().batch_pause("id").await` | `POST /sms/batches/{id}/pause` | `sms.send` | — | توقف ارسال تدریجی |
| `irnoti.sms().batch_resume("id").await` | `POST /sms/batches/{id}/resume` | `sms.send` | — | ادامهٔ ارسال تدریجی |
| `irnoti.sms().check("id").await` | `POST /sms/messages/{id}/check` | `sms.read` | — | استعلام فوری وضعیت تحویل |

## phonebook

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.phonebook().list_groups().await` | `GET /phonebook/groups` | `phonebook.read` | — | گروه‌های دفترچه تلفن |
| `irnoti.phonebook().create_group(json!({…})).await` | `POST /phonebook/groups` | `phonebook.write` | — | ساخت گروه |
| `irnoti.phonebook().add_contacts("id", json!({…})).await` | `POST /phonebook/groups/{id}/contacts` | `phonebook.write` | — | افزودن مخاطب |
| `irnoti.phonebook().get_group("id").await` | `GET /phonebook/groups/{id}` | `phonebook.read` | — | جزئیات گروه |
| `irnoti.phonebook().update_group("id", json!({…})).await` | `PATCH /phonebook/groups/{id}` | `phonebook.write` | — | ویرایش گروه |
| `irnoti.phonebook().delete_group("id").await` | `DELETE /phonebook/groups/{id}` | `phonebook.write` | — | حذف گروه |
| `irnoti.phonebook().list_group_contacts("id", json!({…})).await` | `GET /phonebook/groups/{id}/contacts` | `phonebook.read` | — | مخاطبین یک گروه |
| `irnoti.phonebook().import_contacts("id", json!({…})).await` | `POST /phonebook/groups/{id}/import` | `phonebook.write` | — | درون‌ریزی مخاطب از فایل |
| `irnoti.phonebook().add_group_members("id", json!({…})).await` | `POST /phonebook/groups/{id}/members` | `phonebook.write` | — | افزودن مخاطب موجود به گروه |
| `irnoti.phonebook().remove_group_member("id", "contactId").await` | `DELETE /phonebook/groups/{id}/contacts/{contactId}` | `phonebook.write` | — | خروج یک مخاطب از گروه |
| `irnoti.phonebook().remove_group_members("id", json!({…})).await` | `POST /phonebook/groups/{id}/members/remove` | `phonebook.write` | — | خروج چند مخاطب از گروه |
| `irnoti.phonebook().list_contacts(json!({…})).await` | `GET /phonebook/contacts` | `phonebook.read` | — | همهٔ مخاطبان |
| `irnoti.phonebook().create_contact(json!({…})).await` | `POST /phonebook/contacts` | `phonebook.write` | — | ساخت مخاطب |
| `irnoti.phonebook().delete_contacts(json!({…})).await` | `POST /phonebook/contacts/delete` | `phonebook.write` | — | حذف گروهی مخاطبان |
| `irnoti.phonebook().update_contact("id", json!({…})).await` | `PATCH /phonebook/contacts/{id}` | `phonebook.write` | — | ویرایش مخاطب |
| `irnoti.phonebook().delete_contact("id").await` | `DELETE /phonebook/contacts/{id}` | `phonebook.write` | — | حذف مخاطب |

## broker

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.broker().list().await` | `GET /broker/bots` | `broker.read` | — | فهرست سرویس‌ها |
| `irnoti.broker().get("id").await` | `GET /broker/bots/{id}` | `broker.read` | — | مشاهدهٔ یک ربات |
| `irnoti.broker().create(json!({…})).await` | `POST /broker/bots` | `broker.write` | — | ثبت سرویس |
| `irnoti.broker().rename("id", json!({…})).await` | `PATCH /broker/bots/{id}` | `broker.write` | — | ویرایش نام |
| `irnoti.broker().replace_token("id", json!({…})).await` | `PUT /broker/bots/{id}/token` | `broker.write` | — | تعویض توکن |
| `irnoti.broker().rotate("id").await` | `POST /broker/bots/{id}/rotate` | `broker.write` | — | لینک جدید |
| `irnoti.broker().delete("id").await` | `DELETE /broker/bots/{id}` | `broker.write` | — | حذف ربات |
| `irnoti.broker().request("id", json!({…})).await` | `POST /broker/bots/{id}/request` | `broker.request` | — | ارسال درخواست به تلگرام |
| `irnoti.broker().get_updates("id", json!({…})).await` | `POST /broker/bots/{id}/updates` | `broker.request` | — | دریافت درخواست‌ها (Polling) |
| `irnoti.broker().get_webhook("id").await` | `GET /broker/bots/{id}/webhook` | `broker.read` | — | وضعیت وب‌هوک |
| `irnoti.broker().set_webhook("id", json!({…})).await` | `PUT /broker/bots/{id}/webhook` | `broker.write` | — | تنظیم آدرس بازگشتی (وب‌هوک) |
| `irnoti.broker().delete_webhook("id").await` | `DELETE /broker/bots/{id}/webhook` | `broker.write` | — | حذف وب‌هوک |
| `irnoti.broker().move_("id", json!({…})).await` | `POST /broker/bots/{id}/move` | `broker.write` | — | انتقال ربات به پروژه |

## wallet

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.wallet().get().await` | `GET /wallet` | `wallet.read` | — | اعتبار |
| `irnoti.wallet().transactions(json!({…})).await` | `GET /wallet/transactions` | `wallet.read` | — | تراکنش‌های کیف پول |

## verify

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.verify().info().await` | `GET /verify/info` | `verify.read` | — | قیمت هر تأیید |
| `irnoti.verify().create(json!({…})).await` | `POST /verify/sessions` | `verify.send` | yes | شروع نشست تأیید |
| `irnoti.verify().list(json!({…})).await` | `GET /verify/sessions` | `verify.read` | — | فهرست نشست‌های تأیید |
| `irnoti.verify().get("id").await` | `GET /verify/sessions/{id}` | `verify.read` | — | وضعیت یک نشست |
| `irnoti.verify().cancel("id").await` | `POST /verify/sessions/{id}/cancel` | `verify.send` | — | لغو نشست |
| `irnoti.verify().stats().await` | `GET /verify/stats` | `verify.read` | — | آمار تأیید |
| `irnoti.verify().public_info("token").await` | `GET /verify/{token}` | — | — | اطلاعات صفحهٔ تأیید |
| `irnoti.verify().public_confirm("token", json!({…})).await` | `POST /verify/{token}/confirm` | — | — | تأیید نشست با کاربر |
| `irnoti.verify().public_resend("token").await` | `POST /verify/{token}/resend` | — | — | ارسال دوبارهٔ کد |

## services

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.services().availability().await` | `GET /services/availability` | `sms.read` | — | سرویس‌های فعال |
| `irnoti.services().prices().await` | `GET /services/prices` | `sms.read` | — | تعرفهٔ سرویس‌ها |
| `irnoti.services().intl_rates().await` | `GET /services/international/rates` | `sms.read` | — | نرخ پیامک بین‌المللی |
| `irnoti.services().voicefiles().await` | `GET /services/voicefile/files` | `sms.read` | — | پیام‌های صوتی آماده |
| `irnoti.services().smart_apps().await` | `GET /services/smart/apps` | `sms.read` | — | اپ‌های اعلان برای ارسال هوشمند |
| `irnoti.services().route("product").await` | `GET /services/{product}/route` | `sms.read` | — | خط ارسال سرویس |
| `irnoti.services().audience("product").await` | `GET /services/{product}/audience` | `sms.read` | — | تعداد مخاطب موجود |
| `irnoti.services().quote("product", json!({…})).await` | `POST /services/{product}/quote` | `sms.read` | — | برآورد قیمت سفارش |
| `irnoti.services().create("product", json!({…})).await` | `POST /services/{product}` | `sms.send` | — | ثبت سفارش سرویس |
| `irnoti.services().list("product").await` | `GET /services/{product}` | `sms.read` | — | سفارش‌های یک سرویس |
| `irnoti.services().get("product", "id").await` | `GET /services/{product}/{id}` | `sms.read` | — | جزئیات سفارش |
| `irnoti.services().refresh("product", "id").await` | `POST /services/{product}/{id}/refresh` | `sms.read` | — | به‌روزرسانی وضعیت سفارش |
| `irnoti.services().cancel("product", "id").await` | `POST /services/{product}/{id}/cancel` | `sms.send` | — | لغو سفارش |

## voip

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.voip().price().await` | `GET /voip/price` | `sms.read` | — | تعرفهٔ تماس |
| `irnoti.voip().call(json!({…})).await` | `POST /voip/calls` | `sms.send` | — | برقراری تماس (Click-to-Call) |
| `irnoti.voip().calls(json!({…})).await` | `GET /voip/calls` | `sms.read` | — | تاریخچهٔ تماس‌ها |
| `irnoti.voip().otp().await` | `POST /voip/otp` | `sms.send` | — | کد تأیید صوتی |
| `irnoti.voip().live().await` | `GET /voip/live` | `sms.read` | — | تماس‌های زنده |

## linkTracker

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.link_tracker().send(json!({…})).await` | `POST /link-tracker/send` | `sms.send` | — | ارسال با لینک کوتاه ردیابی‌شده |
| `irnoti.link_tracker().holdouts().await` | `GET /link-tracker/holdouts` | `sms.read` | — | آزمون‌های در انتظار تصمیم |
| `irnoti.link_tracker().holdout_now("id").await` | `POST /link-tracker/holdouts/{id}/send-now` | `sms.send` | — | تعیین فوری برندهٔ آزمون |
| `irnoti.link_tracker().campaigns().await` | `GET /link-tracker/campaigns` | `sms.read` | — | کمپین‌های لینک‌دار |
| `irnoti.link_tracker().campaign("batchId").await` | `GET /link-tracker/campaigns/{batchId}` | `sms.read` | — | گزارش کمپین لینک‌دار |

## numberBanks

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.number_banks().list().await` | `GET /number-banks` | `sms.read` | — | فهرست بانک‌های شماره |
| `irnoti.number_banks().facets("id").await` | `GET /number-banks/{id}/facets` | `sms.read` | — | فیلترهای بانک |
| `irnoti.number_banks().quote(json!({…})).await` | `POST /number-banks/quote` | `sms.read` | — | برآورد هزینهٔ ارسال از بانک |
| `irnoti.number_banks().send(json!({…})).await` | `POST /number-banks/send` | `sms.send` | — | ارسال به شماره‌های بانک |

## projectSms

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.project_sms().send(json!({…})).await` | `POST /project-sms/send` | `project.sms.send` | — | ارسال پیامک پروژه |
| `irnoti.project_sms().pattern(json!({…})).await` | `POST /project-sms/pattern` | `project.sms.send` | — | ارسال پترن پروژه |
| `irnoti.project_sms().quote(json!({…})).await` | `POST /project-sms/quote` | `project.sms.read` | — | برآورد هزینهٔ پیامک پروژه |
| `irnoti.project_sms().messages(json!({…})).await` | `GET /project-sms/messages` | `project.sms.read` | — | پیام‌های پروژه |
| `irnoti.project_sms().usage(json!({…})).await` | `GET /project-sms/usage` | `project.sms.read` | — | مصرف بستهٔ پروژه |

## bots

| Call | HTTP | Scope | Sandbox | What it does |
|---|---|---|---|---|
| `irnoti.bots().info().await` | `GET /botbuilder/info` | `bot.read` | — | اطلاعات ربات‌ساز |
| `irnoti.bots().list(json!({…})).await` | `GET /botbuilder/bots` | `bot.read` | — | فهرست ربات‌ها |
| `irnoti.bots().get("id").await` | `GET /botbuilder/bots/{id}` | `bot.read` | — | جزئیات ربات |
| `irnoti.bots().customers("id", json!({…})).await` | `GET /botbuilder/bots/{id}/customers` | `bot.read` | — | مشتریان ربات |
| `irnoti.bots().subscribers("id", json!({…})).await` | `GET /botbuilder/bots/{id}/subscribers` | `bot.read` | — | مشترکین ربات |
| `irnoti.bots().messages("id", json!({…})).await` | `GET /botbuilder/bots/{id}/messages` | `bot.read` | — | پیام‌های ارسالی ربات |
| `irnoti.bots().stats("id").await` | `GET /botbuilder/bots/{id}/stats` | `bot.read` | — | آمار ارسال ربات |
| `irnoti.bots().shop_orders("id", json!({…})).await` | `GET /botbuilder/bots/{id}/shop/orders` | `bot.read` | — | سفارش‌های فروشگاه ربات |
| `irnoti.bots().shop_stats("id").await` | `GET /botbuilder/bots/{id}/shop/stats` | `bot.read` | — | آمار فروشگاه ربات |
| `irnoti.bots().send("id", json!({…})).await` | `POST /botbuilder/bots/{id}/send` | `bot.send` | — | ارسال پیام از ربات |
| `irnoti.bots().otp("id", json!({…})).await` | `POST /botbuilder/bots/{id}/otp` | `bot.send` | — | ارسال کد تأیید از ربات |
