import tseslint from 'typescript-eslint';

export default tseslint.config(
  ...tseslint.configs.strict,
  { files: ['src/**/*.ts'], rules: { '@typescript-eslint/no-explicit-any': 'error', eqeqeq: 'error' } },
  { files: ['test/**/*.mjs'], languageOptions: { sourceType: 'module' } },
);
