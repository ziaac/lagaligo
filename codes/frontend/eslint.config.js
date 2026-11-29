import js from "@eslint/js";
import react from "eslint-plugin-react";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["build/**", ".react-router/**", "node_modules/**"] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: ["app/**/*.tsx"],
    plugins: { react },
    rules: {
      // All UI text comes from app/i18n/*.json. No literal text in components.
      "react/jsx-no-literals": ["error", { noStrings: true, ignoreProps: true }],
    },
  },
);