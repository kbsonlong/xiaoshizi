import type { ChangeEvent, Dispatch, SetStateAction } from "react";
import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { listen } from "@tauri-apps/api/event";
import { analyzeTransactionImage, analyzeTransactionText } from "@/lib/api/ai";
import { asrStartListening, asrStopListening } from "@/lib/api/asr";
import { extractErrorMessage } from "@/lib/error-utils";
import { TransactionDialog } from "@/components/transaction/transaction-dialog";
import {
  TransactionFilters,
  type TransactionFiltersValue,
} from "@/components/transaction/transaction-filters";
import { TransactionList } from "@/components/transaction/transaction-list";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { useSettingsStore } from "@/lib/store/settings-store";
import { useTransactionStore } from "@/lib/store/transaction-store";
import type {
  AiTransactionSuggestion,
  Category,
  TransactionInput,
} from "@/types";

type SortField = "date" | "amount" | "title" | "category";
type SortDirection = "asc" | "desc";
type DraftTransactionType = "expense" | "income";
type AiDraftState = {
  title: string;
  amount: string;
  category: string;
  account: string;
  transactionType: DraftTransactionType;
  notes: string;
  date: string;
};

const PAGE_SIZE_OPTIONS = [10, 20, 50];
const EMPTY_AI_DRAFT: AiDraftState = {
  title: "",
  amount: "",
  category: "",
  account: "现金",
  transactionType: "expense",
  notes: "",
  date: "",
};

export function TransactionPage() {
  const {
    transactions,
    categories,
    loading,
    fetchBootstrap,
    addTransaction,
    deleteTransaction,
    updateTransaction,
  } = useTransactionStore();
  const { fetchSettings, localPreferences, ocrModel, asrModel } = useSettingsStore();
  const [filters, setFilters] = useState<TransactionFiltersValue>({
    query: "",
    type: "all",
    category: "all",
  });
  const [sortField, setSortField] = useState<SortField>("date");
  const [sortDirection, setSortDirection] = useState<SortDirection>("desc");
  const [pageSize, setPageSize] = useState<number>(10);
  const [page, setPage] = useState<number>(1);
  const [addDialogOpenSignal, setAddDialogOpenSignal] = useState<number>(0);
  const [aiInput, setAiInput] = useState("");
  const [aiLoading, setAiLoading] = useState(false);
  const [aiError, setAiError] = useState<string | null>(null);
  const [aiNotice, setAiNotice] = useState<string | null>(null);
  const [aiSuggestion, setAiSuggestion] = useState<AiTransactionSuggestion | null>(null);
  const [aiDraft, setAiDraft] = useState<AiDraftState>(EMPTY_AI_DRAFT);
  const [aiDraftVersion, setAiDraftVersion] = useState(0);
  const [ocrFileName, setOcrFileName] = useState<string | null>(null);
  const [asrListening, setAsrListening] = useState(false);
  const [asrText, setAsrText] = useState("");
  const [asrError, setAsrError] = useState<string | null>(null);
  const [asrDownloadOpen, setAsrDownloadOpen] = useState(false);
  const [asrDownloadNotice, setAsrDownloadNotice] = useState<string | null>(null);
  const imageInputRef = useRef<HTMLInputElement | null>(null);
  const previousAutoOpenRef = useRef(false);
  const safeCategories = sanitizeCategories(categories);
  const accountOptions = sanitizeAccountOptions(localPreferences.accountOptions);

  useEffect(() => {
    void fetchBootstrap();
    void fetchSettings();
  }, [fetchBootstrap, fetchSettings]);

  useEffect(() => {
    let unlistenPartial: (() => void) | null = null;
    let unlistenFinal: (() => void) | null = null;
    let unlistenError: (() => void) | null = null;

    void (async () => {
      unlistenPartial = await listen<{ text: string }>("asr_partial", (event) => {
        setAsrText(event.payload.text);
      });

      unlistenFinal = await listen<{ text: string }>("asr_final", (event) => {
        const text = event.payload.text;
        setAsrText(text);
        setAsrListening(false);
        void handleVoiceFinal(text);
      });

      unlistenError = await listen<{ message: string }>("asr_error", (event) => {
        setAsrError(event.payload.message);
        setAsrListening(false);
      });
    })();

    return () => {
      unlistenPartial?.();
      unlistenFinal?.();
      unlistenError?.();
    };
  }, []);

  useEffect(() => {
    setPageSize(localPreferences.defaultPageSize);
  }, [localPreferences.defaultPageSize]);

  useEffect(() => {
    const wasEnabled = previousAutoOpenRef.current;
    const isEnabled = localPreferences.autoOpenAddDialog;

    if (!isEnabled) {
      setAddDialogOpenSignal(0);
    } else if (!wasEnabled) {
      setAddDialogOpenSignal((value) => value + 1);
    }

    previousAutoOpenRef.current = isEnabled;
  }, [localPreferences.autoOpenAddDialog]);

  useEffect(() => {
    if (!ocrModel.downloading) {
      if (ocrModel.ready && aiNotice?.includes("本地 OCR 模型缺失")) {
        setAiNotice("本地 OCR 模型已下载完成，可以重新上传截图识别。");
      }
      return;
    }

    const timer = window.setInterval(() => {
      void fetchSettings();
    }, 3000);

    return () => window.clearInterval(timer);
  }, [aiNotice, fetchSettings, ocrModel.downloading, ocrModel.ready]);

  useEffect(() => {
    if (!asrModel.downloading) {
      return;
    }

    const timer = window.setInterval(() => {
      void fetchSettings();
    }, 3000);

    return () => window.clearInterval(timer);
  }, [asrModel.downloading, fetchSettings]);

  const filteredTransactions = transactions.filter((transaction) => {
    const query = filters.query.trim().toLowerCase();
    const matchesQuery =
      query.length === 0 ||
      transaction.title.toLowerCase().includes(query) ||
      transaction.account.toLowerCase().includes(query) ||
      (transaction.notes ?? "").toLowerCase().includes(query);
    const matchesType =
      filters.type === "all" || transaction.transactionType === filters.type;
    const matchesCategory =
      filters.category === "all" || transaction.category === filters.category;

    return matchesQuery && matchesType && matchesCategory;
  });

  const sortedTransactions = [...filteredTransactions].sort((left, right) => {
    const multiplier = sortDirection === "asc" ? 1 : -1;
    switch (sortField) {
      case "category":
        return left.category.localeCompare(right.category, "zh-CN") * multiplier;
      case "amount":
        return (left.amount - right.amount) * multiplier;
      case "title":
        return left.title.localeCompare(right.title, "zh-CN") * multiplier;
      case "date":
      default:
        return (
          (new Date(left.date).getTime() - new Date(right.date).getTime()) *
          multiplier
        );
    }
  });

  const totalPages = Math.max(1, Math.ceil(sortedTransactions.length / pageSize));
  const currentPage = Math.min(page, totalPages);
  const startIndex = (currentPage - 1) * pageSize;
  const pagedTransactions = sortedTransactions.slice(
    startIndex,
    startIndex + pageSize,
  );

  useEffect(() => {
    setPage(1);
  }, [filters, sortField, sortDirection, pageSize]);

  async function handleAiAnalyze() {
    const text = aiInput.trim();
    if (!text) {
      setAiError("先输入一段要识别的记账文本");
      return;
    }

    setAiLoading(true);
    setAiError(null);
    setAiNotice(null);
    setOcrFileName(null);
    try {
      const suggestion = await analyzeTransactionText({ text });
      applySuggestionToDraft(
        suggestion,
        setAiSuggestion,
        setAiDraft,
        accountOptions,
        localPreferences.defaultAccount,
      );
    } catch (error) {
      setAiError(extractErrorMessage(error, "AI 识别失败"));
    } finally {
      setAiLoading(false);
    }
  }

  async function handleVoiceFinal(text: string) {
    const input = text.trim();
    if (!input) {
      return;
    }

    setAiInput(input);
    setAiLoading(true);
    setAiError(null);
    setAiNotice(null);
    setOcrFileName(null);

    try {
      const suggestion = await analyzeTransactionText({ text: input });
      applySuggestionToDraft(
        suggestion,
        setAiSuggestion,
        setAiDraft,
        accountOptions,
        localPreferences.defaultAccount,
      );
      setAiDraftVersion((value) => value + 1);
      setAddDialogOpenSignal((value) => value + 1);
    } catch (error) {
      setAiError(extractErrorMessage(error, "AI 识别失败"));
    } finally {
      setAiLoading(false);
    }
  }

  const asrDownloadDialog =
    asrDownloadOpen && typeof document !== "undefined"
      ? createPortal(
          <div className="fixed inset-0 z-[120] flex items-center justify-center bg-black/20 p-4 backdrop-blur-sm">
            <Card className="w-full max-w-lg">
              <div className="flex items-start justify-between gap-4">
                <div>
                  <h3 className="text-lg font-bold">正在准备语音识别</h3>
                  <p className="mt-2 text-sm text-muted-foreground">
                    {asrDownloadNotice ??
                      "本地语音识别模型缺失，系统会在后台自动下载。下载完成后即可开始语音记账。"}
                  </p>
                </div>
                <Button variant="ghost" type="button" onClick={() => setAsrDownloadOpen(false)}>
                  关闭
                </Button>
              </div>
              <div className="mt-5 space-y-2 text-sm text-muted-foreground">
                <div className="flex items-center justify-between gap-3">
                  <span>下载进度</span>
                  <span>{asrModel.progressPercent.toFixed(1)}%</span>
                </div>
                <div className="h-2 overflow-hidden rounded-full bg-secondary">
                  <div
                    className="h-full rounded-full bg-primary transition-[width] duration-300"
                    style={{
                      width: `${Math.max(0, Math.min(100, asrModel.progressPercent))}%`,
                    }}
                  />
                </div>
                <div>{asrModel.message}</div>
                {asrModel.currentFile ? <div>当前步骤：{asrModel.currentFile}</div> : null}
              </div>
            </Card>
          </div>,
          document.body,
        )
      : null;

  async function handleImageSelected(event: ChangeEvent<HTMLInputElement>) {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = "";

    if (!file) {
      return;
    }

    if (!file.type.startsWith("image/")) {
      setAiError("只能上传账单截图或图片文件");
      return;
    }

    setAiLoading(true);
    setAiError(null);
    setAiNotice(null);
    setOcrFileName(file.name);
    try {
      const base64Data = await readFileAsBase64(file);
      const suggestion = await analyzeTransactionImage({
        fileName: file.name,
        mediaType: file.type || "image/png",
        base64Data,
      });
      applySuggestionToDraft(
        suggestion,
        setAiSuggestion,
        setAiDraft,
        accountOptions,
        localPreferences.defaultAccount,
      );
    } catch (error) {
      const message = extractErrorMessage(error, "AI 识别失败");
      if (message.startsWith("OCR_MODEL_DOWNLOAD_STARTED::")) {
        const notice = message.replace("OCR_MODEL_DOWNLOAD_STARTED::", "");
        void fetchSettings();
        setAiNotice(notice);
        return;
      }
      setAiError(message);
    } finally {
      setAiLoading(false);
    }
  }

  function buildSuggestionInput() {
    const amount = Number(aiDraft.amount);
    if (!aiDraft.title.trim() || !aiDraft.category || !Number.isFinite(amount) || amount <= 0) {
      return null;
    }

    return {
      title: aiDraft.title.trim(),
      amount,
      category: aiDraft.category,
      account: normalizeAccountValue(
        aiDraft.account,
        accountOptions,
        localPreferences.defaultAccount,
      ),
      transactionType: aiDraft.transactionType,
      notes: aiDraft.notes.trim() ? aiDraft.notes.trim() : null,
      date: aiDraft.date || new Date().toISOString(),
    } satisfies TransactionInput;
  }

  async function handleDirectAddFromSuggestion() {
    const input = buildSuggestionInput();
    if (!input) {
      setAiError("识别结果还不完整，至少需要金额和分类才能直接新增");
      return;
    }

    setAiError(null);
    await addTransaction(input);
  }

  function applySuggestionToDialog() {
    const input = buildSuggestionInput();
    if (!aiSuggestion) {
      return;
    }
    setAiDraft({
      title: input?.title ?? aiDraft.title ?? aiSuggestion.title ?? "",
      amount:
        input?.amount != null
          ? String(input.amount)
          : aiDraft.amount ||
            (aiSuggestion.amount != null ? String(aiSuggestion.amount) : ""),
      category: input?.category ?? aiDraft.category ?? aiSuggestion.category ?? "",
      account:
        input?.account ??
        aiDraft.account ??
        aiSuggestion.account ??
        localPreferences.defaultAccount,
      transactionType:
        input?.transactionType ??
        aiDraft.transactionType ??
        normalizeTransactionType(aiSuggestion.transactionType),
      notes: input?.notes ?? aiDraft.notes ?? aiSuggestion.notes ?? "",
      date: input?.date ?? new Date().toISOString(),
    });
    setAiDraftVersion((value) => value + 1);
    setAddDialogOpenSignal((value) => value + 1);
  }

  const aiDraftType = aiDraft.transactionType;
  const aiDraftCategories = safeCategories.filter(
    (category) => category.kind === aiDraftType,
  );

  return (
    <div className="space-y-6">
      {asrDownloadDialog}
      <Card>
        <div className="flex flex-col gap-4 lg:flex-row lg:items-start lg:justify-between">
          <div>
            <h2 className="text-xl font-bold">AI 录入助手</h2>
            <p className="mt-2 text-sm text-muted-foreground">
              输入一句自然语言，系统会先调用云端 OpenAI 兼容接口，失败时自动回退本地轻量模型。
            </p>
            <p className="mt-1 text-sm text-muted-foreground">
              也可以直接上传账单截图，先做 OCR 提取，再生成记账建议。
            </p>
          </div>
          <div className="text-sm text-muted-foreground">
            当前默认账户：{localPreferences.defaultAccount}
          </div>
        </div>
        <div className="mt-5 grid gap-4 lg:grid-cols-[1.5fr_1fr]">
          <div className="space-y-3">
            <textarea
              className="min-h-28 w-full rounded-2xl border border-border bg-white px-4 py-3 text-sm outline-none transition focus:border-primary"
              onChange={(event) => setAiInput(event.currentTarget.value)}
              placeholder="例如：今天中午和同事吃饭花了 68 元，走招商银行卡"
              value={aiInput}
            />
            <div className="flex justify-end">
              <div className="flex flex-wrap justify-end gap-3">
                <input
                  ref={imageInputRef}
                  accept="image/*"
                  className="hidden"
                  onChange={(event) => void handleImageSelected(event)}
                  type="file"
                />
                <Button
                  disabled={aiLoading || asrListening}
                  onClick={() => {
                    setAsrError(null);
                    setAsrText("");
                    void (async () => {
                      try {
                        setAsrDownloadNotice(null);
                        setAsrListening(true);
                        await asrStartListening();
                      } catch (error) {
                        setAsrListening(false);
                        const message = extractErrorMessage(error, "语音识别启动失败");
                        if (message.startsWith("ASR_MODEL_DOWNLOAD_STARTED::")) {
                          const notice = message.replace(
                            "ASR_MODEL_DOWNLOAD_STARTED::",
                            "",
                          );
                          setAsrDownloadNotice(notice);
                          setAsrDownloadOpen(true);
                          void fetchSettings();
                          return;
                        }
                        setAsrError(message);
                      }
                    })();
                  }}
                  type="button"
                  variant="secondary"
                >
                  {asrListening ? "语音中..." : "语音记账"}
                </Button>
                <Button
                  disabled={!asrListening}
                  onClick={() => {
                    setAsrListening(false);
                    void asrStopListening();
                  }}
                  type="button"
                  variant="ghost"
                >
                  停止语音
                </Button>
                <Button
                  disabled={aiLoading}
                  onClick={() => imageInputRef.current?.click()}
                  type="button"
                  variant="secondary"
                >
                  上传账单截图
                </Button>
                <Button
                  disabled={aiLoading}
                  onClick={() => void handleAiAnalyze()}
                  type="button"
                >
                  {aiLoading ? "识别中..." : "AI 识别"}
                </Button>
              </div>
            </div>
            {asrText ? (
              <div className="rounded-2xl border border-border/70 bg-white/70 px-4 py-3 text-sm text-muted-foreground">
                语音识别：{asrText}
              </div>
            ) : null}
            {asrError ? (
              <div className="rounded-2xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-600">
                {asrError}
              </div>
            ) : null}
            {ocrFileName ? (
              <div className="text-sm text-muted-foreground">
                最近识别图片：{ocrFileName}
              </div>
            ) : null}
            {aiNotice ? (
              <div className="rounded-2xl border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-700">
                {aiNotice}
              </div>
            ) : null}
            {ocrModel.downloading ? (
              <div className="rounded-2xl border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-700">
                <p>OCR 模型下载中：{ocrModel.progressPercent.toFixed(1)}%</p>
                <p className="mt-1">{ocrModel.message}</p>
                {ocrModel.currentFile ? (
                  <p className="mt-1">当前文件：{ocrModel.currentFile}</p>
                ) : null}
                <div className="mt-3 h-2 overflow-hidden rounded-full bg-amber-100">
                  <div
                    className="h-full rounded-full bg-amber-500 transition-[width] duration-300"
                    style={{ width: `${Math.max(0, Math.min(100, ocrModel.progressPercent))}%` }}
                  />
                </div>
              </div>
            ) : null}
            {aiError ? (
              <div className="rounded-2xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-600">
                {aiError}
              </div>
            ) : null}
          </div>
          <div className="rounded-2xl border border-border/70 bg-white/70 px-4 py-4 text-sm">
            <p className="font-semibold">识别结果</p>
            {aiSuggestion ? (
              <>
                <div className="mt-3 grid gap-3">
                  <label className="space-y-2">
                    <span className="text-xs text-muted-foreground">标题</span>
                    <Input
                      value={aiDraft.title}
                      onChange={(event) => {
                        const nextTitle = event.currentTarget.value;
                        setAiDraft((current) => ({
                          ...current,
                          title: nextTitle,
                        }));
                      }}
                    />
                  </label>
                  <div className="grid gap-3 md:grid-cols-2">
                    <label className="space-y-2">
                      <span className="text-xs text-muted-foreground">金额</span>
                      <Input
                        type="number"
                        step="0.01"
                        value={aiDraft.amount}
                        onChange={(event) => {
                          const nextAmount = event.currentTarget.value;
                          setAiDraft((current) => ({
                            ...current,
                            amount: nextAmount,
                          }));
                        }}
                      />
                    </label>
                    <label className="space-y-2">
                      <span className="text-xs text-muted-foreground">账户</span>
                      <Select
                        value={normalizeAccountValue(
                          aiDraft.account,
                          accountOptions,
                          localPreferences.defaultAccount,
                        )}
                        onChange={(event) => {
                          const nextAccount = event.currentTarget.value;
                          setAiDraft((current) => ({
                            ...current,
                            account: nextAccount,
                          }));
                        }}
                      >
                        {accountOptions.map((account) => (
                          <option key={account} value={account}>
                            {account}
                          </option>
                        ))}
                      </Select>
                    </label>
                  </div>
                  <div className="grid gap-3 md:grid-cols-2">
                    <label className="space-y-2">
                      <span className="text-xs text-muted-foreground">类型</span>
                      <Select
                        value={aiDraftType}
                        onChange={(event) => {
                          const nextType = normalizeTransactionType(
                            event.currentTarget.value,
                          );
                          setAiDraft((current) => ({
                            ...current,
                            transactionType: nextType,
                            category:
                              safeCategories.find((item) => item.kind === nextType)?.name ?? "",
                          }));
                        }}
                      >
                        <option value="expense">支出</option>
                        <option value="income">收入</option>
                      </Select>
                    </label>
                    <label className="space-y-2">
                      <span className="text-xs text-muted-foreground">分类</span>
                      <Select
                        value={aiDraft.category}
                        onChange={(event) => {
                          const nextCategory = event.currentTarget.value;
                          setAiDraft((current) => ({
                            ...current,
                            category: nextCategory,
                          }));
                        }}
                      >
                        <option value="">请选择分类</option>
                        {aiDraftCategories.map((category) => (
                          <option key={category.id} value={category.name}>
                            {category.name}
                          </option>
                        ))}
                      </Select>
                    </label>
                  </div>
                </div>
                <p className="mt-1">
                  来源：{aiSuggestion.provider} / {aiSuggestion.model}
                </p>
                <p className="mt-1">置信度：{Math.round(aiSuggestion.confidence * 100)}%</p>
                {aiSuggestion.fallbackReason ? (
                  <p className="mt-1 text-amber-700">
                    回退原因：{aiSuggestion.fallbackReason}
                  </p>
                ) : null}
                {aiSuggestion.sourceText ? (
                  <div className="mt-3 rounded-2xl border border-border/70 bg-secondary/50 px-4 py-3">
                    <p className="text-xs font-semibold text-muted-foreground">
                      OCR 提取文本
                    </p>
                    <p className="mt-2 whitespace-pre-wrap break-all text-sm text-foreground/80">
                      {aiSuggestion.sourceText}
                    </p>
                  </div>
                ) : null}
                <div className="mt-4 flex flex-wrap gap-3">
                  <Button
                    disabled={aiLoading}
                    onClick={() => void handleDirectAddFromSuggestion()}
                    type="button"
                  >
                    直接新增记录
                  </Button>
                  <Button
                    variant="secondary"
                    onClick={applySuggestionToDialog}
                    type="button"
                  >
                    弹窗修改后新增
                  </Button>
                </div>
              </>
            ) : (
              <p className="mt-3 text-muted-foreground">
              识别后会显示金额、分类和标题建议。
              </p>
            )}
          </div>
        </div>
      </Card>

      <Card>
        <div className="flex flex-col gap-3 lg:flex-row lg:items-end lg:justify-between">
          <div>
            <h1 className="text-2xl font-bold">交易记录</h1>
            <p className="mt-3 text-sm text-muted-foreground">
              现在已经支持新增、搜索、筛选、排序、分页和直接编辑已有交易。
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-3">
            <div className="text-sm text-muted-foreground">
              共 {filteredTransactions.length} / {transactions.length} 条
            </div>
              <TransactionDialog
              categories={safeCategories}
              accountOptions={accountOptions}
              defaultAccount={localPreferences.defaultAccount}
              description="在这里快速录入新交易。按 Enter 可以直接保存。"
              draftValues={toDialogDraft(aiDraft)}
              draftVersion={aiDraftVersion}
              loading={loading}
              openSignal={addDialogOpenSignal}
              submitLabel="保存交易"
              title="新增交易"
              triggerLabel="新增交易"
              onSubmit={addTransaction}
            />
          </div>
        </div>
        <div className="mt-5">
          <TransactionFilters
            categories={safeCategories}
            value={filters}
            onChange={setFilters}
          />
        </div>
        <div className="mt-4 grid gap-3 md:grid-cols-[1fr_auto]">
          <p className="text-sm text-muted-foreground">
            直接点击表头的名称、分类、日期、金额即可切换排序方向。
          </p>
          <Select
            value={String(pageSize)}
            onChange={(event) => setPageSize(Number(event.currentTarget.value))}
          >
            {PAGE_SIZE_OPTIONS.map((size) => (
              <option key={size} value={size}>
                每页 {size} 条
              </option>
            ))}
          </Select>
        </div>
      </Card>

      <TransactionList
        transactions={pagedTransactions}
        onDelete={deleteTransaction}
        onSort={(field) => {
          if (sortField === field) {
            setSortDirection((value) => (value === "asc" ? "desc" : "asc"));
            return;
          }
          setSortField(field);
          setSortDirection(field === "title" || field === "category" ? "asc" : "desc");
        }}
        onEdit={(transaction) => (
          <TransactionDialog
            categories={safeCategories}
            accountOptions={accountOptions}
            description="更新名称、金额、分类、账户和时间。"
            initialTransaction={transaction}
            loading={loading}
            submitLabel="保存修改"
            title="编辑交易"
            triggerLabel="编辑"
            triggerVariant="ghost"
            onSubmit={(input) => updateTransaction(transaction.id, input)}
          />
        )}
        sortDirection={sortDirection}
        sortField={sortField}
      />

      <Card>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <p className="text-sm text-muted-foreground">
            第 {currentPage} / {totalPages} 页，当前显示第{" "}
            {pagedTransactions.length === 0 ? 0 : startIndex + 1} -{" "}
            {startIndex + pagedTransactions.length} 条
          </p>
          <div className="flex gap-3">
            <button
              className="rounded-lg border border-border bg-white px-4 py-2 text-sm disabled:cursor-not-allowed disabled:opacity-50"
              disabled={currentPage <= 1}
              onClick={() => setPage((value) => Math.max(1, value - 1))}
              type="button"
            >
              上一页
            </button>
            <button
              className="rounded-lg border border-border bg-white px-4 py-2 text-sm disabled:cursor-not-allowed disabled:opacity-50"
              disabled={currentPage >= totalPages}
              onClick={() => setPage((value) => Math.min(totalPages, value + 1))}
              type="button"
            >
              下一页
            </button>
          </div>
        </div>
      </Card>
    </div>
  );
}

function normalizeAccountValue(
  value: string | undefined | null,
  accountOptions: string[],
  defaultAccount: string,
) {
  if (value && accountOptions.includes(value)) {
    return value;
  }
  if (accountOptions.includes(defaultAccount)) {
    return defaultAccount;
  }
  return accountOptions[0] ?? "现金";
}

function normalizeTransactionType(
  value: string | undefined | null,
): DraftTransactionType {
  return value === "income" ? "income" : "expense";
}

function toDialogDraft(draft: AiDraftState): Partial<TransactionInput> | undefined {
  const amount = Number(draft.amount);

  return {
    title: draft.title || undefined,
    amount: Number.isFinite(amount) && amount > 0 ? amount : undefined,
    category: draft.category || undefined,
    account: draft.account || undefined,
    transactionType: draft.transactionType,
    notes: draft.notes || null,
    date: draft.date || undefined,
  };
}

function sanitizeCategories(value: unknown): Category[] {
  if (!Array.isArray(value)) {
    return [];
  }

  return value.filter((item): item is Category => {
    if (!item || typeof item !== "object") {
      return false;
    }

    const candidate = item as Partial<Category>;
    return (
      typeof candidate.id === "number" &&
      typeof candidate.name === "string" &&
      typeof candidate.kind === "string"
    );
  });
}

function sanitizeAccountOptions(value: unknown): string[] {
  if (!Array.isArray(value)) {
    return ["现金", "银行卡", "微信", "支付宝"];
  }

  const normalized = value
    .map((item) => (typeof item === "string" ? item.trim() : ""))
    .filter((item, index, array) => item.length > 0 && array.indexOf(item) === index);

  return normalized.length > 0
    ? normalized
    : ["现金", "银行卡", "微信", "支付宝"];
}

function applySuggestionToDraft(
  suggestion: AiTransactionSuggestion,
  setAiSuggestion: Dispatch<SetStateAction<AiTransactionSuggestion | null>>,
  setAiDraft: Dispatch<SetStateAction<AiDraftState>>,
  accountOptions: string[],
  defaultAccount: string,
) {
  setAiSuggestion(suggestion);
  setAiDraft({
    title: suggestion.title ?? "",
    amount:
      suggestion.amount != null && Number.isFinite(suggestion.amount)
        ? String(suggestion.amount)
        : "",
    category: suggestion.category ?? "",
    account: normalizeAccountValue(
      suggestion.account,
      accountOptions,
      defaultAccount,
    ),
    transactionType: normalizeTransactionType(suggestion.transactionType),
    notes: suggestion.notes ?? "",
    date: new Date().toISOString(),
  });
}

function readFileAsBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error("读取图片失败"));
    reader.onload = () => {
      const result = reader.result;
      if (typeof result !== "string") {
        reject(new Error("图片读取结果无效"));
        return;
      }

      const base64Data = result.includes(",") ? result.split(",")[1] : result;
      if (!base64Data) {
        reject(new Error("图片内容为空"));
        return;
      }
      resolve(base64Data);
    };
    reader.readAsDataURL(file);
  });
}
