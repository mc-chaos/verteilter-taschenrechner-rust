const SERVICE_NAME = "calculator-webui-browser";
const TRACEPARENT_PATTERN = /^([0-9a-f]{2})-([0-9a-f]{32})-([0-9a-f]{16})-([0-9a-f]{2})$/;
const ZERO_TRACE_ID = "0".repeat(32);
const ZERO_SPAN_ID = "0".repeat(16);

function randomHex(byteLength) {
  const bytes = new Uint8Array(byteLength);
  crypto.getRandomValues(bytes);
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function unixNanoNow() {
  return (BigInt(Date.now()) * 1_000_000n).toString();
}

export function createTraceContext(parentContext = null) {
  const traceId = parentContext?.traceId || randomHex(16);
  const spanId = randomHex(8);
  const parentSpanId = parentContext?.parentSpanId || "";
  return { traceId, spanId, parentSpanId, traceparent: `00-${traceId}-${spanId}-01` };
}

// Aktueller Trace der WebUI. Jeder Request ohne expliziten Parent läuft darunter.
let currentParentContext = null;

export function setCurrentTraceContext(context) {
  currentParentContext = context
    ? { traceId: context.traceId, parentSpanId: context.parentSpanId || "" }
    : null;
}

export function currentTraceContext() {
  return currentParentContext;
}

// Tauscht die TraceID global aus: alle folgenden Requests laufen unter der
// neuen Trace, bis die nächste Berechnung wieder eine neue anstößt.
export function startNewTrace() {
  const context = createTraceContext(null);
  setCurrentTraceContext({ traceId: context.traceId, parentSpanId: "" });
  return context;
}

export function readInitialPageTraceContext(doc = document) {
  const meta = doc.querySelector('meta[name="otel-traceparent"]');
  const content = (meta?.getAttribute("content") || "").trim().toLowerCase();
  if (!content) {
    return null;
  }

  const match = TRACEPARENT_PATTERN.exec(content);
  if (!match) {
    return null;
  }

  const [, version, traceId, spanId] = match;
  if (version === "ff" || traceId === ZERO_TRACE_ID || spanId === ZERO_SPAN_ID) {
    return null;
  }
  return { traceId, parentSpanId: spanId };
}

function buildSpan(context, name, startTimeUnixNano, endTimeUnixNano, kind, attributes = []) {
  const span = {
    traceId: context.traceId,
    spanId: context.spanId,
    name,
    kind,
    startTimeUnixNano,
    endTimeUnixNano,
    attributes,
    droppedAttributesCount: 0,
    events: [],
    droppedEventsCount: 0,
    links: [],
    droppedLinksCount: 0,
    status: {},
  };
  if (context.parentSpanId) {
    span.parentSpanId = context.parentSpanId;
  }
  return span;
}

function resource(attributes) {
  return {
    attributes: [
      { key: "service.name", value: { stringValue: SERVICE_NAME } },
      ...attributes,
    ],
  };
}

async function postJson(path, payload, traceparent = null) {
  const headers = { "Content-Type": "application/json" };
  if (traceparent) {
    headers.traceparent = traceparent;
  }
  return fetch(path, {
    method: "POST",
    headers,
    body: JSON.stringify(payload),
    keepalive: true,
  });
}

// Ein Export gilt nur als angenommen, wenn der Gateway mit 2xx antwortet.
async function ensureAccepted(signal, response) {
  if (!response.ok) {
    throw new Error(`${signal}-Export wurde mit HTTP ${response.status} abgelehnt.`);
  }
  return response;
}

// Ein fehlgeschlagener Export darf die UI nicht brechen, aber auch nicht
// verschwinden: Er wird mit Signal und Fehler auf der Konsole gemeldet.
function reportExportFailure(signal, error) {
  console.warn(`OTel-Export fehlgeschlagen (${signal}):`, error);
}

async function exportSpans(traceparent, spans) {
  const response = await postJson(
    "/otel/v1/traces",
    {
      resourceSpans: [
        {
          resource: resource([]),
          scopeSpans: [{ scope: { name: SERVICE_NAME }, spans }],
        },
      ],
    },
    traceparent,
  );
  return ensureAccepted("Span", response);
}

export function exportBrowserMetric(name, value, attributes = []) {
  return postJson("/otel/v1/metrics", {
    resourceMetrics: [
      {
        resource: resource([]),
        scopeMetrics: [
          {
            scope: { name: SERVICE_NAME },
            metrics: [
              {
                name,
                unit: "ms",
                gauge: {
                  dataPoints: [
                    { asDouble: value, timeUnixNano: unixNanoNow(), attributes },
                  ],
                },
              },
            ],
          },
        ],
      },
    ],
  })
    .then((response) => ensureAccepted("Metrik", response))
    .catch((error) => reportExportFailure("Metrik", error));
}

export function exportBrowserLog(severityText, severityNumber, bodyText, traceContext = null) {
  const logRecord = {
    timeUnixNano: unixNanoNow(),
    severityNumber,
    severityText,
    body: { stringValue: bodyText },
  };
  if (traceContext?.traceId) {
    logRecord.traceId = traceContext.traceId;
  }
  if (traceContext?.spanId) {
    logRecord.spanId = traceContext.spanId;
  }

  return postJson("/otel/v1/logs", {
    resourceLogs: [
      {
        resource: resource([]),
        scopeLogs: [{ scope: { name: SERVICE_NAME }, logRecords: [logRecord] }],
      },
    ],
  })
    .then((response) => ensureAccepted("Log", response))
    .catch((error) => reportExportFailure("Log", error));
}

function describeRequest(input, options) {
  const method = (
    options.method || (typeof input === "object" && input?.method) || "GET"
  ).toUpperCase();
  let path = "";
  try {
    path = new URL(typeof input === "string" ? input : input.url, "http://localhost").pathname;
  } catch {
    path = typeof input === "string" ? input : "";
  }
  return { method, path };
}

function httpAttributes(method, path) {
  return [
    { key: "http.request.method", value: { stringValue: method } },
    { key: "url.path", value: { stringValue: path } },
  ];
}

export async function withInteractionSpan(name, fn, parentContext = null) {
  const context = createTraceContext(parentContext ?? currentParentContext);
  const startTimeUnixNano = unixNanoNow();
  const pendingSpans = [];
  const interactionContext = { traceId: context.traceId, parentSpanId: context.spanId, pendingSpans };

  try {
    return await fn(interactionContext);
  } finally {
    const endTimeUnixNano = unixNanoNow();
    const interactionSpan = buildSpan(
      context,
      name,
      startTimeUnixNano,
      endTimeUnixNano,
      1,
    );
    void exportSpans(context.traceparent, [interactionSpan, ...pendingSpans]).catch(
      (error) => reportExportFailure("Span", error),
    );

    const durationMs = Number(BigInt(endTimeUnixNano) - BigInt(startTimeUnixNano)) / 1_000_000;
    void exportBrowserMetric("webui.interaction.duration_ms", durationMs, [
      { key: "interaction.name", value: { stringValue: name } },
    ]);
    void exportBrowserLog("INFO", 9, `Interaktion ${name} abgeschlossen`, {
      traceId: context.traceId,
      spanId: context.spanId,
    });
  }
}

export async function tracedFetch(input, options = {}, spanName = "webui.request", parentContext = null) {
  const context = createTraceContext(parentContext ?? currentParentContext);
  const headers = new Headers(options.headers);
  headers.set("traceparent", context.traceparent);
  const startTimeUnixNano = unixNanoNow();
  const { method, path } = describeRequest(input, options);
  const attributes = httpAttributes(method, path);
  let response = null;

  try {
    response = await fetch(input, { ...options, headers });
    attributes.push({ key: "http.response.status_code", value: { intValue: String(response.status) } });
    return response;
  } finally {
    const span = buildSpan(
      context,
      spanName,
      startTimeUnixNano,
      unixNanoNow(),
      3,
      attributes,
    );
    if (parentContext?.pendingSpans) {
      parentContext.pendingSpans.push(span);
    } else {
      void exportSpans(context.traceparent, [span]).catch((error) =>
        reportExportFailure("Span", error),
      );
    }
  }
}
