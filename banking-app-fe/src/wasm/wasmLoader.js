/**
 * WASM Loader for Banking Crypto Module
 *
 * This module handles loading and initializing the WASM crypto module.
 * It provides a singleton instance and helper functions to use WASM features.
 */

let wasmModule = null;
let wasmInitialized = false;
let initPromise = null;

/**
 * Initialize the WASM module
 * @returns {Promise<Object>} The initialized WASM module
 */
export async function initWasm() {
  if (wasmInitialized && wasmModule) {
    return wasmModule;
  }

  if (initPromise) {
    return initPromise;
  }

  initPromise = (async () => {
    try {
      // Dynamic import of the WASM module
      // Note: You need to build the WASM module first and copy the pkg folder
      // to the public directory or configure webpack to handle it
      const wasm = await import('../../wasm-crypto/pkg/wasm_crypto.js');
      await wasm.default();

      wasmModule = wasm;
      wasmInitialized = true;

      console.log('[WASM] Crypto module loaded successfully');
      return wasm;
    } catch (error) {
      console.error('[WASM] Failed to load crypto module:', error);
      // Return a fallback object with stub functions
      return createFallback();
    }
  })();

  return initPromise;
}

/**
 * Create fallback JavaScript implementations if WASM fails to load
 */
function createFallback() {
  console.warn('[WASM] Using JavaScript fallback implementations');

  return {
    validate_password_strength: (password) => {
      let score = 0;
      const suggestions = [];

      if (password.length >= 8) score += 20;
      else suggestions.push("Password should be at least 8 characters long");

      if (password.length >= 12) score += 10;
      if (password.length >= 16) score += 10;
      if (/[A-Z]/.test(password)) score += 15;
      else suggestions.push("Add uppercase letters");

      if (/[a-z]/.test(password)) score += 15;
      else suggestions.push("Add lowercase letters");

      if (/[0-9]/.test(password)) score += 15;
      else suggestions.push("Add numbers");

      if (/[^A-Za-z0-9]/.test(password)) score += 15;
      else suggestions.push("Add special characters");

      const strength = score <= 30 ? "Weak" : score <= 60 ? "Medium" : score <= 80 ? "Strong" : "Very Strong";

      return { score, strength, suggestions };
    },

    validate_account_number: (accountNumber) => {
      return accountNumber.length >= 10 &&
             accountNumber.length <= 16 &&
             /^\d+$/.test(accountNumber);
    },

    validate_email: (email) => {
      return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email);
    },

    calculate_simple_interest: (principal, rate, time) => {
      return (principal * rate * time) / 100;
    },

    calculate_compound_interest: (principal, rate, time, frequency) => {
      const n = frequency;
      const r = rate / 100;
      const amount = principal * Math.pow(1 + r / n, n * time);
      return amount - principal;
    },

    format_currency: (amount, currency) => {
      return `${currency} ${amount.toFixed(2)}`;
    },

    validate_iban: (iban) => {
      const cleaned = iban.replace(/\s/g, '').toUpperCase();
      return cleaned.length >= 15 && cleaned.length <= 34 && /^[A-Z]{2}\d{2}/.test(cleaned);
    },

    generate_transaction_id: () => {
      return `TXN-${Math.random().toString(36).substring(2, 15)}${Math.random().toString(36).substring(2, 15)}`;
    }
  };
}

/**
 * Get the WASM module (initializes if not already initialized)
 * @returns {Promise<Object>} The WASM module
 */
export async function getWasm() {
  return await initWasm();
}

/**
 * Check if WASM is available and initialized
 * @returns {boolean} True if WASM is available
 */
export function isWasmAvailable() {
  return wasmInitialized;
}

// Export convenience functions that automatically handle initialization
export const wasmHelpers = {
  validatePassword: async (password) => {
    const wasm = await getWasm();
    return wasm.validate_password_strength(password);
  },

  validateAccountNumber: async (accountNumber) => {
    const wasm = await getWasm();
    return wasm.validate_account_number(accountNumber);
  },

  validateEmail: async (email) => {
    const wasm = await getWasm();
    return wasm.validate_email(email);
  },

  calculateSimpleInterest: async (principal, rate, time) => {
    const wasm = await getWasm();
    return wasm.calculate_simple_interest(principal, rate, time);
  },

  calculateCompoundInterest: async (principal, rate, time, frequency) => {
    const wasm = await getWasm();
    return wasm.calculate_compound_interest(principal, rate, time, frequency);
  },

  formatCurrency: async (amount, currency = 'USD') => {
    const wasm = await getWasm();
    return wasm.format_currency(amount, currency);
  },

  validateIban: async (iban) => {
    const wasm = await getWasm();
    return wasm.validate_iban(iban);
  },

  generateTransactionId: async () => {
    const wasm = await getWasm();
    return wasm.generate_transaction_id();
  },

  sha256Hash: async (input) => {
    const wasm = await getWasm();
    return wasm.sha256_hash(input);
  }
};

export default wasmHelpers;
