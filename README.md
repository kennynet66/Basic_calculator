# 🧮 Basic Calculator (Rust CLI)

A simple **command-line calculator** written in Rust that takes input from command-line arguments and performs basic arithmetic operations.

---

## 🚀 Features

- Accepts two numbers and an operator as command-line arguments  
- Supports:
  - Addition (`+`)
  - Subtraction (`-`)
  - Multiplication (`*`, `x`, or `X`)
  - Division (`/`)
- Displays formatted output in the form `a + b = result`

---

## 🧠 How It Works

This calculator uses Rust’s `std::env::args` to read command-line arguments.  
It extracts:
1. The first number  
2. The operator  
3. The second number  

Then it parses the numbers into floating-point values (`f32`), performs the calculation using a `match` expression, and prints the formatted result.

---

## 📦 Usage

### 1. Clone the repository
```bash
git clone git@github.com:kennynet66/Basic_calculator.git
cd Basic_calculator