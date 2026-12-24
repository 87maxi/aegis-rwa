const nextEslintConfig = require('next/core-web-vitals')

/** @type {import('eslint').Linter.Config} */
module.exports = {
  ...nextEslintConfig,
  root: true,
  env: {
    browser: true,
    es2020: true,
    node: true,
  },
  extends: ['eslint:recommended', 'plugin:react/recommended', 'plugin:react/jsx-runtime', 'next/core-web-vitals'],
  ignorePatterns: ['.next', 'node_modules'],
  plugins: ['react'],
  rules: {
    'react/react-in-jsx-scope': 'off',
  },
  settings: {
    react: {
      version: 'detect',
    },
  },
}
