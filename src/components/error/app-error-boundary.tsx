import React from "react";

type AppErrorBoundaryState = {
  error: Error | null;
};

export class AppErrorBoundary extends React.Component<
  React.PropsWithChildren,
  AppErrorBoundaryState
> {
  state: AppErrorBoundaryState = {
    error: null,
  };

  static getDerivedStateFromError(error: Error): AppErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error) {
    console.error("AppErrorBoundary caught error", error);
  }

  render() {
    if (this.state.error) {
      return (
        <div className="min-h-screen bg-orange-50 px-6 py-10 text-slate-900">
          <div className="mx-auto max-w-3xl rounded-3xl border border-red-200 bg-white p-6 shadow-sm">
            <h1 className="text-2xl font-bold">页面发生错误</h1>
            <p className="mt-3 text-sm text-slate-600">
              已阻止白屏。请把下面这段错误信息发给我继续定位。
            </p>
            <pre className="mt-4 overflow-auto rounded-2xl bg-slate-900 p-4 text-xs text-slate-100">
              {this.state.error.stack || this.state.error.message}
            </pre>
          </div>
        </div>
      );
    }

    return this.props.children;
  }
}
