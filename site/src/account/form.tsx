// The pieces of the forms of the account.

import { useId, useState } from "react";
import { asApiError, type ApiError } from "../data/api";

export const NAME_RULE = "Da 3 a 16 lettere, cifre o _";
export const PASSWORD_RULE = "Almeno 8 caratteri";

/** Whether the answer is about the password that was typed, which is then useless. */
export const refusedPassword = (error: ApiError) => [400, 401, 403].includes(error.status);

/** One request at a time, and what the server said if it refused. */
export function useSending() {
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string>();
  const send = async (work: () => Promise<void>, refused?: (error: ApiError) => void) => {
    if (sending) return;
    setSending(true);
    setError(undefined);
    try {
      await work();
    } catch (problem) {
      const failure = asApiError(problem);
      setError(failure.message);
      refused?.(failure);
    } finally {
      setSending(false);
    }
  };
  return { sending, error, send };
}

export function FormError({ text }: { text: string | undefined }) {
  return text ? <p className="form-error" role="alert">{text}</p> : null;
}

/** Blocked while sending, but still where the keyboard is. */
export function Submit({ sending, children }: { sending: boolean; children: string }) {
  return (
    <button className="button" type="submit" aria-disabled={sending}>
      {sending ? "Un momento…" : children}
    </button>
  );
}

type Props = Omit<React.InputHTMLAttributes<HTMLInputElement>, "onChange" | "value"> & {
  label: string;
  rule?: string;
  value: string;
  onChange: (value: string) => void;
};

export function Field({ label, rule, value, onChange, type = "text", ...input }: Props) {
  const id = useId();
  const [shown, setShown] = useState(false);
  const secret = type === "password";
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      <div>
        <input
          {...input}
          id={id}
          type={secret && shown ? "text" : type}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          aria-describedby={rule ? `${id}-rule` : undefined}
          autoCapitalize="none"
          spellCheck={false}
          required
        />
        {secret && (
          <button className="reveal" type="button" aria-pressed={shown} aria-controls={id} onClick={() => setShown(!shown)}>
            Mostra<span className="hidden"> {label.toLowerCase()}</span>
          </button>
        )}
      </div>
      {rule && <p id={`${id}-rule`} className="rule">{rule}</p>}
    </div>
  );
}
