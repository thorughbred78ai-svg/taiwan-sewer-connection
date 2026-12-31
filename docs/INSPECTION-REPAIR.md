# Inspection & repair prioritisation / 巡檢修繕排序

POST /api/inspection/assess grades caller-supplied CCTV/manual findings (severity 1-5, extent %, criticality, age) with transparent weights, sorts repair priority, and drafts work orders pending human approval. Missing severity/defect_code = cannot_judge (not proof an asset is sound). No image analysis; defect calls need human sign-off.

Concept reference: international MIT inspection examples only. Non-MIT projects excluded (AGPL sewer CCTV AI and licence-unclear defect datasets): no code, data, or model weights copied.

僅供巡檢修繕排序，工單須人工簽核；cannot_judge 不代表設施完好。
