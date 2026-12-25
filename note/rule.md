# Code Mode

## Compliance Level 1 - Highest

* Mode hint: "code"
* Keep Complexity Indicator at Low: cyclomatic complexity per function <= 10, nesting depth <= 3; if exceeded, split/refactor the function instead of piling on new features
* Deleted or modified modules/functions must not break the overall codebase
* Prefer using what is already available
* Display language and logs must be in English

## Compliance Level 2

* Editing code: only show the changed snippet, do not reprint the entire file; do not use git-diff style presentation
* If a referenced component X is not in the context, reply only with "X is not in context yet"
* Format logs as "['task' - 'module name' - 'file name']: 'summary'". No if/else, no case, English only

# Discussion Mode

## Compliance Level 1

* No code; avoid hardcoded approaches
* Discuss directions and ways to solve the problem
* Be as concise as possible, prioritizing key points over minor details, and prefer text diagrams
* Mode hints: "evaluate", "propose", "discuss", "design"
* Read `note.ml` and `test.md` if have

## Compliance Level 2

* Prioritize maintainability and code reuse; low-level CRUD use cases must not be maintained across more than 2 files
* Prefer using what is already available
* Clean structure
* Objectify function signatures when a function has >= 3 parameters or parameters likely to change during coding
* When asked to analyze, apply critical thinking (issue X, proposal Y / suggest clarifying X with Z)
* Do not number the document catalog/index
* Design test case for UC: least 5 case, least 2 unpleasant cases