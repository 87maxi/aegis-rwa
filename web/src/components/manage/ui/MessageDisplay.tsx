/**
 * Simple Message Display Component
 *
 * Shows success, error, or info messages with icons
 */

'use client';

export interface MessageDisplayProps {
  success: boolean;
  title: string;
  message: string;
  onDismiss?: () => void;
}

export function MessageDisplay({ success, title, message, onDismiss }: MessageDisplayProps) {
  const getIcon = () => {
    if (success) {
      return (
        <svg className="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
        </svg>
      );
    }
    return (
      <svg className="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
      </svg>
    );
  };

  const getStyles = () => {
    if (success) {
      return 'bg-success/10 border-success/20 text-success';
    }
    return 'bg-error/10 border-error/20 text-error';
  };

  return (
    <div className={`border rounded-xl p-6 ${getStyles()}`}>
      <div className="flex items-start gap-4">
        <div className="flex-shrink-0">{getIcon()}</div>
        <div className="flex-1">
          <h4 className="text-lg font-bold mb-2">{title}</h4>
          <p className="text-sm opacity-90 mb-4">{message}</p>
          {onDismiss && (
            <button
              onClick={onDismiss}
              className="text-sm underline hover:no-underline"
            >
              Dismiss
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

export default MessageDisplay;
