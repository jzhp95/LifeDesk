import {
  invokeCommand,
  type CardStatementDto,
  type CreditCardDto,
  type ParsedStatementPreview,
  type ParsedStatementTx,
  type StatementCommitResult,
} from '@/shared/types/ipc';

export function listCreditCards(): Promise<CreditCardDto[]> {
  return invokeCommand<CreditCardDto[]>('list_credit_cards');
}

export function createCreditCard(input: {
  accountId: string;
  issuer: string;
  last4?: string;
  limitMinor: number;
  temporaryLimitMinor?: number;
  temporaryUntil?: string;
  billingDay: number;
  dueDay: number;
  annualFeeMinor?: number;
  waiverRule?: string;
}): Promise<CreditCardDto> {
  return invokeCommand<CreditCardDto>('create_credit_card', { input });
}

export function listCardStatements(cardId: string): Promise<CardStatementDto[]> {
  return invokeCommand<CardStatementDto[]>('list_card_statements', { cardId });
}

export function recordCardRepayment(input: {
  statementId: string;
  fromAccountId: string;
  amountMinor: number;
  occurredOn: string;
  note?: string;
}): Promise<CardStatementDto> {
  return invokeCommand<CardStatementDto>('record_card_repayment', { input });
}

export function previewCcbPdfStatement(
  cardId: string,
  bytes: number[],
): Promise<ParsedStatementPreview> {
  return invokeCommand<ParsedStatementPreview>('preview_ccb_pdf_statement', { cardId, bytes });
}

export function commitParsedStatement(
  cardId: string,
  statementInput: {
    cardId: string;
    periodStart: string;
    periodEnd: string;
    dueOn: string;
    totalMinor: number;
    minPaymentMinor?: number;
  } | null,
  transactions: ParsedStatementTx[],
): Promise<StatementCommitResult> {
  return invokeCommand<StatementCommitResult>('commit_parsed_statement', {
    cardId,
    statementInput,
    transactions,
  });
}
