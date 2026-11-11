export type Workspace = { id: number; name: string; owner_id: string };
export type User = { id: string; name: string; email: string; email_verified: boolean; image_url?: string | null };
export type Invitation = { id: string; workspace_id: number; workspace_name: string; invited_by: User; role: string; status: string; expires_at: number };
export type WorkspaceMember = { user: User; role: string };
export type ExplorerFolder = { id: number; name: string; parent_id: number | null; position: number };
export type ExplorerEntry = { id: number; name: string; folder_id: number | null; position: number };
export type WorkspaceOverview = {
	workspace: Workspace;
	folders: ExplorerFolder[];
	tables: ExplorerEntry[];
	documents: ExplorerEntry[];
};
export type ArithmeticOperator = 'Add' | 'Subtract' | 'Multiply' | 'Divide';
export type ColumnFormulaToken = { Column: number } | { Operator: ArithmeticOperator };
export type ColumnKind = string | { Select: { options: string[] } } | { Formula: { expression: ColumnFormulaToken[] } };
export type TableColumn = { id: number; name: string; kind: ColumnKind };
export type TableRow = { id: number; values: Record<string, string> };
export type SummaryOperation = 'Sum' | 'Count' | 'Average' | 'Minimum' | 'Maximum';
export type SummaryExpressionToken = { Summary: number } | { Operator: ArithmeticOperator };
export type SummarySource =
	| { Table: { operation: SummaryOperation; value_column_id: number; filter_column_id: number | null; filter_value: string } }
	| { Formula: { expression: SummaryExpressionToken[] } };
export type SummaryDefinition = { id: number; title: string; source: SummarySource };
export type TableSnapshot = { columns: TableColumn[]; rows: TableRow[]; total_rows: number; summaries: SummaryDefinition[] };
export type TableView = { sortColumnId: number | null; sortDirection: 'asc' | 'desc' | null; filters: Record<string, string> };
export type DocumentData = { id: number; name: string; content: string; workspace_id: number };
