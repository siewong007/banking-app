/**
 * React Hook for using WASM functionality
 *
 * This hook provides a convenient way to use WASM functions in React components.
 * It handles initialization and provides loading/error states.
 */

import { useState, useEffect } from 'react';
import { initWasm, isWasmAvailable } from '../wasm/wasmLoader';

/**
 * Custom hook to use WASM module in React components
 * @returns {Object} { wasm, loading, error, isAvailable }
 */
export function useWasm() {
  const [wasm, setWasm] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  useEffect(() => {
    let isMounted = true;

    async function loadWasm() {
      try {
        setLoading(true);
        const wasmModule = await initWasm();

        if (isMounted) {
          setWasm(wasmModule);
          setError(null);
        }
      } catch (err) {
        console.error('[useWasm] Error loading WASM:', err);
        if (isMounted) {
          setError(err);
        }
      } finally {
        if (isMounted) {
          setLoading(false);
        }
      }
    }

    loadWasm();

    return () => {
      isMounted = false;
    };
  }, []);

  return {
    wasm,
    loading,
    error,
    isAvailable: isWasmAvailable()
  };
}

/**
 * Hook for password validation with WASM
 * @param {string} password - Password to validate
 * @returns {Object} { result, loading, error }
 */
export function usePasswordValidation(password) {
  const [result, setResult] = useState(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(null);
  const { wasm } = useWasm();

  useEffect(() => {
    if (!wasm || !password) {
      setResult(null);
      return;
    }

    try {
      setLoading(true);
      const validationResult = wasm.validate_password_strength(password);
      setResult(validationResult);
      setError(null);
    } catch (err) {
      console.error('[usePasswordValidation] Error:', err);
      setError(err);
    } finally {
      setLoading(false);
    }
  }, [wasm, password]);

  return { result, loading, error };
}

/**
 * Hook for account number validation with WASM
 * @param {string} accountNumber - Account number to validate
 * @returns {Object} { isValid, loading, error }
 */
export function useAccountValidation(accountNumber) {
  const [isValid, setIsValid] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(null);
  const { wasm } = useWasm();

  useEffect(() => {
    if (!wasm || !accountNumber) {
      setIsValid(false);
      return;
    }

    try {
      setLoading(true);
      const valid = wasm.validate_account_number(accountNumber);
      setIsValid(valid);
      setError(null);
    } catch (err) {
      console.error('[useAccountValidation] Error:', err);
      setError(err);
      setIsValid(false);
    } finally {
      setLoading(false);
    }
  }, [wasm, accountNumber]);

  return { isValid, loading, error };
}

/**
 * Hook for interest calculation with WASM
 * @param {Object} params - { principal, rate, time, compound, frequency }
 * @returns {Object} { interest, loading, error }
 */
export function useInterestCalculation({ principal, rate, time, compound = false, frequency = 12 }) {
  const [interest, setInterest] = useState(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(null);
  const { wasm } = useWasm();

  useEffect(() => {
    if (!wasm || !principal || !rate || !time) {
      setInterest(0);
      return;
    }

    try {
      setLoading(true);
      const calculated = compound
        ? wasm.calculate_compound_interest(principal, rate, time, frequency)
        : wasm.calculate_simple_interest(principal, rate, time);

      setInterest(calculated);
      setError(null);
    } catch (err) {
      console.error('[useInterestCalculation] Error:', err);
      setError(err);
      setInterest(0);
    } finally {
      setLoading(false);
    }
  }, [wasm, principal, rate, time, compound, frequency]);

  return { interest, loading, error };
}

export default useWasm;
