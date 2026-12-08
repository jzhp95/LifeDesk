import { z } from 'zod';

export const createAccountSchema = z.object({
  name: z.string().trim().min(1, '账户名称不能为空').max(80, '账户名称不能超过 80 个字符'),
  kind: z.enum(['asset', 'liability', 'income', 'expense', 'equity']),
  subtype: z.string().trim().min(1, '账户子类型不能为空').max(40, '账户子类型不能超过 40 个字符'),
  currency: z
    .string()
    .trim()
    .transform((v) => v.toUpperCase())
    .refine((v) => /^[A-Z]{3}$/.test(v), '币种必须为 3 位大写 ISO 4217 代码（如 CNY、USD）'),
  openingBalanceText: z.string().trim().min(1, '请输入期初金额（可填 0）'),
  occurredOn: z.string().regex(/^\d{4}-\d{2}-\d{2}$/, '日期格式必须为 YYYY-MM-DD'),
});

export const updateAccountSchema = z.object({
  name: z.string().trim().min(1, '账户名称不能为空').max(80, '账户名称不能超过 80 个字符'),
  subtype: z.string().trim().min(1, '账户子类型不能为空').max(40, '账户子类型不能超过 40 个字符'),
});

export const adjustBalanceSchema = z.object({
  targetBalanceText: z.string().trim().min(1, '请输入调整后的目标余额'),
  occurredOn: z.string().regex(/^\d{4}-\d{2}-\d{2}$/, '日期格式必须为 YYYY-MM-DD'),
  note: z.string().trim().max(120, '备注不能超过 120 个字符').optional(),
});
