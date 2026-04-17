/**
 * 模板变量提取（前端，极简正则，仅列出变量名供对话框填值）。
 *
 * 渲染统一走后端 Tera（api.expandTemplate），前端不引入模板引擎——
 * 这样前后端只有一个渲染真相源，避免两端引擎行为不一致的 bug。
 *
 * 语法（Tera/Jinja2）：`{{ name }}` / `{{ name | filter }}` / `{% if %}` `{% for %}`
 * extractVariables 只提取顶层简单变量 `{{ name }}`；控制结构 / 嵌套（`{{ obj.field }}`）不提取
 * （对话框只填顶层变量，模板作者自行处理控制结构内的变量）。
 */

/** 模板变量定义（对话框用） */
export interface TemplateVar {
  name: string;
}

const VAR_RE = /\{\{\s*([a-zA-Z_][a-zA-Z0-9_]*)/g;

/** 从模板正文提取简单变量名（`{{ name }}` 形式，按首次出现去重保序）。 */
export function extractVariables(body: string): TemplateVar[] {
  const result: TemplateVar[] = [];
  const seen = new Set<string>();
  VAR_RE.lastIndex = 0;
  let m: RegExpExecArray | null;
  while ((m = VAR_RE.exec(body)) !== null) {
    const name = m[1];
    if (seen.has(name)) continue;
    seen.add(name);
    result.push({ name });
  }
  return result;
}
