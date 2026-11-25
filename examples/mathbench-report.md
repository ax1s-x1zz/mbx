# MathBench report

`source: /tmp/opencode/cells-now.json · 59426319 bytes · sha256 45c2dc82cf803d8d · 65400 cells · 109 arms · 600 items`

## Overview

| metric | value |
| --- | --- |
| cells | 65,400 |
| arms (models) | 109 |
| items (questions) | 600 |
| tracks | T1, T4 |
| total cost (USD) | 126291.65 |
| total output tokens | 8,557,882,035 |
| total reasoning tokens | 5,604,433,681 |
| tool calls | 3,055,680 |
| tool errors | 263,895 |
| tool timeouts | 135,652 |

## Status distribution

| status | cells | pct |
| --- | --- | --- |
| done | 50,365 | 77.0 |
| measure_excluded | 9,860 | 15.1 |
| context_exhausted | 4,294 | 6.6 |
| (null) | 417 | 0.6 |
| model_context_limit | 371 | 0.6 |
| refused | 88 | 0.1 |
| harness_invalid | 5 | 0.0 |

## Class distribution

| klass | cells | pct |
| --- | --- | --- |
| wrong | 36,861 | 56.4 |
| full | 18,169 | 27.8 |
| excluded | 9,860 | 15.1 |
| na | 417 | 0.6 |
| refused | 88 | 0.1 |
| void | 5 | 0.0 |

## Track distribution

| track | label | cells | pct |
| --- | --- | --- | --- |
| T1 | 단답형 | 40,875 | 62.5 |
| T4 | Lean형 | 24,525 | 37.5 |

## By class (klass)

| klass | cells | pct |
| --- | --- | --- |
| wrong | 36,861 | 56.4 |
| full | 18,169 | 27.8 |
| excluded | 9,860 | 15.1 |
| na | 417 | 0.6 |
| refused | 88 | 0.1 |
| void | 5 | 0.0 |

## By status

| status | cells | pct |
| --- | --- | --- |
| done | 50,365 | 77.0 |
| measure_excluded | 9,860 | 15.1 |
| context_exhausted | 4,294 | 6.6 |
| (null) | 417 | 0.6 |
| model_context_limit | 371 | 0.6 |
| refused | 88 | 0.1 |
| harness_invalid | 5 | 0.0 |

## Capability vs infrastructure

| bucket | cells | pct |
| --- | --- | --- |
| infrastructure (excluded / context / harness) | 14,530 | 22.2 |
| measured outcomes (done / refused / pending) | 50,870 | 77.8 |

`infrastructure` cells did not measure model capability; counting them as wrong understates capability and overstates harness robustness.

## Failed tool calls

| metric | value |
| --- | --- |
| cells with failed calls | 8,961 |
| share of cells (pct) | 13.7 |
| failed calls (total) | 165,681 |
| failed-call wall time (h) | 2031.8 |
| failed-call cost (USD) | 139573.74 |

`failed_calls` counts tool calls that did not return, as published. These are harness/tooling events, not model capability, and their cost produces no answer.

## Per-arm cost efficiency

| arm | name | vendor | cells | score | mean | cost_usd | score/usd | usd/cell |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| hy4-flash | Hy4 flash | Tencent | 600 | 217 | 0.362 | 9.26 | 23.443 | 0.0154 |
| plamo3-prime | PLaMo 3.0 Prime | Preferred Networks | 600 | 14 | 0.023 | 4.43 | 3.162 | 0.0074 |
| mercury-3 | Mercury 3 | Inception | 600 | 177 | 0.410 | 64.61 | 2.739 | 0.1077 |
| mercury25 | Mercury 2.5 | Inception | 600 | 67 | 0.155 | 25.28 | 2.650 | 0.0421 |
| muse-glimmer-30b | Muse Glimmer 30B | Meta | 600 | 110 | 0.275 | 72.65 | 1.514 | 0.1211 |
| luna6 | GPT-6 Luna | OpenAI | 600 | 245 | 0.408 | 167.08 | 1.466 | 0.2785 |
| mimo-v2.6-flash | MiMo V2.6 Flash | Xiaomi | 600 | 194 | 0.324 | 135.08 | 1.436 | 0.2251 |
| qwen3.8-flash | Qwen3.8 Flash | Alibaba | 600 | 197 | 0.329 | 141.53 | 1.392 | 0.2359 |
| deepseek-v4.1-flash-1017 | DeepSeek V4.1 Flash 1017 | DeepSeek | 600 | 232 | 0.387 | 182.60 | 1.271 | 0.3043 |
| dsflash41 | DeepSeek V4.1 Flash | DeepSeek | 600 | 222 | 0.370 | 196.90 | 1.127 | 0.3282 |
| sol62 | GPT-6.2 Sol | OpenAI | 600 | 393 | 0.659 | 357.38 | 1.100 | 0.5956 |
| laguna-s-2.1 | Laguna S 2.1 | Poolside | 600 | 123 | 0.302 | 113.89 | 1.080 | 0.1898 |
| hy4 | Hy4 | Tencent | 600 | 247 | 0.412 | 238.19 | 1.037 | 0.3970 |
| terra61 | GPT-6.1 Terra | OpenAI | 600 | 335 | 0.558 | 349.47 | 0.959 | 0.5824 |
| solar-mini4 | Solar Mini 4 | Upstage | 600 | 105 | 0.175 | 112.16 | 0.936 | 0.1869 |
| solar-pro4 | Solar Pro 4 | Upstage | 600 | 113 | 0.210 | 128.19 | 0.882 | 0.2137 |
| sol61 | GPT-6.1 Sol | OpenAI | 600 | 365 | 0.608 | 422.42 | 0.864 | 0.7040 |
| mimo26-0925 | MiMo V2.6 Pro | Xiaomi | 600 | 217 | 0.362 | 322.48 | 0.673 | 0.5375 |
| ernie-5.5-flash-preview | ERNIE 5.5 Flash Preview | Baidu | 600 | 199 | 0.497 | 298.28 | 0.667 | 0.4971 |
| muse-ember | Muse Ember | Meta | 600 | 246 | 0.410 | 382.89 | 0.642 | 0.6382 |
| ling-3.1-flash-1019 | Ling-3.1-flash-1019 | inclusionAI | 600 | 195 | 0.328 | 333.19 | 0.585 | 0.5553 |
| inkling-2-mini | Inkling 2 Mini | Thinking Machines Lab | 600 | 141 | 0.352 | 256.82 | 0.549 | 0.4280 |
| minimax-m3.1-flash | MiniMax-M3.1-Flash | MiniMax | 600 | 169 | 0.282 | 310.85 | 0.544 | 0.5181 |
| inkling-2-small | Inkling 2 Small | Thinking Machines Lab | 600 | 210 | 0.350 | 434.33 | 0.484 | 0.7239 |
| glm-5.3-flash | GLM 5.3 Flash | Z.ai | 600 | 201 | 0.336 | 462.33 | 0.435 | 0.7705 |
| inkling-small | Inkling-Small | Thinking Machines Lab | 600 | 121 | 0.202 | 298.70 | 0.405 | 0.4978 |
| hy4-preview | Hy4 preview | Tencent | 600 | 240 | 0.400 | 625.78 | 0.384 | 1.0430 |
| astra62 | GPT-6.2 Astra | OpenAI | 600 | 412 | 0.691 | 1099.50 | 0.375 | 1.8325 |
| longcat-2.5 | LongCat-2.5 | Meituan | 600 | 178 | 0.303 | 477.82 | 0.373 | 0.7964 |
| longcat-2.0 | LongCat-2.0 | Meituan | 600 | 105 | 0.176 | 288.39 | 0.364 | 0.4806 |
| haiku-5-5 | Claude Haiku 5.5 | Anthropic | 600 | 299 | 0.498 | 890.29 | 0.336 | 1.4838 |
| sol6 | GPT-6 Sol | OpenAI | 600 | 317 | 0.528 | 1095.63 | 0.289 | 1.8260 |
| step5-preview | Step 5 Preview | StepFun | 600 | 188 | 0.313 | 690.97 | 0.272 | 1.1516 |
| gemini-3.8-flash | Gemini 3.8 Flash | Google | 600 | 216 | 0.360 | 841.62 | 0.257 | 1.4027 |
| command-a-plus | Command A+ | Cohere | 600 | 60 | 0.100 | 243.37 | 0.247 | 0.4056 |
| mistral-large-4-1029 | Mistral Large 4 | Mistral AI | 600 | 187 | 0.313 | 761.71 | 0.245 | 1.2695 |
| deepseek-v4-pro | DeepSeek V4 Pro | DeepSeek | 600 | 215 | 0.358 | 883.75 | 0.243 | 1.4729 |
| minimax-m3 | MiniMax-M3 | MiniMax | 600 | 105 | 0.263 | 472.85 | 0.222 | 0.7881 |
| ernie-5.1 | ERNIE 5.1 | Baidu | 600 | 90 | 0.150 | 411.85 | 0.219 | 0.6864 |
| astra | GPT-6 Astra | OpenAI | 600 | 360 | 0.602 | 2117.07 | 0.170 | 3.5284 |
| gemini-4-hydrogen | Gemini 4 Hydrogen | Google | 600 | 344 | 0.573 | 2117.03 | 0.162 | 3.5284 |
| qwen4-max | Qwen4 Max | Alibaba | 600 | 252 | 0.420 | 1687.71 | 0.149 | 2.8128 |
| gemini-4-argon | Gemini 4 Argon | Google | 600 | 335 | 0.558 | 2499.26 | 0.134 | 4.1654 |
| terra | GPT-5.6 Terra | OpenAI | 600 | 280 | 0.467 | 2291.76 | 0.122 | 3.8196 |
| mai-thinking-1 | MAI-Thinking-1 | Microsoft | 600 | 61 | 0.102 | 515.16 | 0.118 | 0.8586 |
| sol | GPT-5.6 Sol | OpenAI | 600 | 310 | 0.517 | 2642.90 | 0.117 | 4.4048 |
| muse-spark-open | Muse Spark Open | Meta | 600 | 160 | 0.267 | 1428.11 | 0.112 | 2.3802 |
| gemini-4-neon | Gemini 4 Neon | Google | 600 | 381 | 0.639 | 3952.99 | 0.096 | 6.5883 |
| gemini-4-carbon | Gemini 4 Carbon | Google | 600 | 373 | 0.623 | 4052.23 | 0.092 | 6.7537 |
| muse | Muse Spark 1.3 | Meta | 600 | 224 | 0.373 | 2448.47 | 0.091 | 4.0808 |
| opus-5-5 | Claude Opus 5.5 | Anthropic | 600 | 373 | 0.622 | 4697.50 | 0.079 | 7.8292 |
| qwen3.8-max | Qwen3.8 Max | Alibaba | 600 | 251 | 0.418 | 3280.82 | 0.077 | 5.4680 |
| kimi-k3.1-pro | Kimi K3.1 Pro | Moonshot | 600 | 273 | 0.455 | 3584.18 | 0.076 | 5.9736 |
| sonnet-5-5 | Claude Sonnet 5.5 | Anthropic | 600 | 361 | 0.602 | 5926.59 | 0.061 | 9.8776 |
| seed-2.1-pro | Seed 2.1 Pro | ByteDance | 600 | 128 | 0.214 | 2137.33 | 0.060 | 3.5622 |
| opus-5 | Claude Opus 5 | Anthropic | 600 | 305 | 0.508 | 5227.72 | 0.058 | 8.7129 |
| inkling | Inkling | Thinking Machines Lab | 600 | 91 | 0.152 | 1641.30 | 0.055 | 2.7355 |
| mistral-medium-3.5 | Mistral Medium 3.5 | Mistral AI | 600 | 73 | 0.122 | 1328.51 | 0.055 | 2.2142 |
| grok | Grok 4.6 | xAI | 600 | 179 | 0.298 | 3270.13 | 0.055 | 5.4502 |
| glm53 | GLM 5.3 | Z.ai | 600 | 233 | 0.388 | 4297.44 | 0.054 | 7.1624 |
| qwen3.8-27b | Qwen3.8 27B | Alibaba | 600 | 153 | 0.273 | 2824.92 | 0.054 | 4.7082 |
| fable-5-2 | Claude Fable 5.2 | Anthropic | 600 | 413 | 0.688 | 8463.39 | 0.049 | 14.1057 |
| fable-5-1 | Claude Fable 5.1 | Anthropic | 600 | 348 | 0.580 | 8510.87 | 0.041 | 14.1848 |
| sonnet-5 | Claude Sonnet 5 | Anthropic | 600 | 222 | 0.370 | 5545.80 | 0.040 | 9.2430 |
| kimi | Kimi K3 | Moonshot | 600 | 237 | 0.395 | 6610.83 | 0.036 | 11.0180 |
| grok47 | Grok 4.7 | xAI | 600 | 186 | 0.311 | 6857.86 | 0.027 | 11.4298 |
| muse-wonder | Muse Wonder | Meta | 600 | 295 | 0.492 | 11729.28 | 0.025 | 19.5488 |
| nemotron35-super-vl | Nemotron 3.5 Super VL | NVIDIA | 600 | 139 | 0.347 | 0.00 | - | 0.0000 |
| flint | Flint | Recursive | 600 | 89 | 0.223 | 0.00 | - | 0.0000 |
| maxwell-v1-flash | Maxwell-V1.0-Flash | Maxwell | 600 | 69 | 0.172 | 0.00 | - | 0.0000 |
| kormo-web-11b | KORMo-Web-11B | KAIST MLP Lab | 600 | 5 | 0.013 | 0.00 | - | 0.0000 |
| gemma-4-31b | Gemma 4 31B | Google | 600 | 93 | 0.233 | 0.00 | - | 0.0000 |
| ling-3.2-flash | Ling-3.2-flash | inclusionAI | 600 | 184 | 0.461 | 0.00 | - | 0.0000 |
| hcxseed32t | HyperCLOVA X SEED Think | NAVER Cloud | 600 | 26 | 0.065 | 0.00 | - | 0.0000 |
| xing4.1-preview | Xing4.1-Preview | China Telecom | 600 | 155 | 0.388 | 0.00 | - | 0.0000 |
| motif3 | Motif 3 | Motif Technologies | 600 | 88 | 0.220 | 0.00 | - | 0.0000 |
| lfm25-24b | LFM2.5 | Liquid AI | 600 | 50 | 0.125 | 0.00 | - | 0.0000 |
| falcon-h1r-7b | Falcon-H1R | TII | 600 | 29 | 0.072 | 0.00 | - | 0.0000 |
| granite-4.2-30b | Granite 4.2 | IBM | 600 | 71 | 0.177 | 0.00 | - | 0.0000 |
| beam-1.0 | Beam 1.0 | Reflection AI | 600 | 151 | 0.378 | 0.00 | - | 0.0000 |
| llmjp4think | LLM-jp-4 Thinking | NII (LLM-jp) | 600 | 14 | 0.035 | 0.00 | - | 0.0000 |
| minicpm5-2b | MiniCPM5 | ModelBest | 600 | 38 | 0.095 | 0.00 | - | 0.0000 |
| iquest-q1 | IQuest-Q1 | IQuest | 600 | 172 | 0.430 | 0.00 | - | 0.0000 |
| gravity30b | Gravity Preview | Trillion Labs | 600 | 25 | 0.062 | 0.00 | - | 0.0000 |
| openpangu-2.0-pro | openPangu-2.0-Pro | Huawei | 600 | 118 | 0.295 | 0.00 | - | 0.0000 |
| xing4.0-29b-a4b | Xing4.0 | China Telecom | 600 | 20 | 0.050 | 0.00 | - | 0.0000 |
| openpangu-2.0-flash | openPangu-2.0-Flash | Huawei | 600 | 100 | 0.250 | 0.00 | - | 0.0000 |
| nemotron-3-ultra-math-rl | Nemotron-3-Labs-Ultra-Math-RL | NVIDIA | 600 | 118 | 0.295 | 0.00 | - | 0.0000 |
| param2-17b-think | Param2 Thinking | BharatGen | 600 | 7 | 0.018 | 0.00 | - | 0.0000 |
| leanstral-1.5 | Leanstral 1.5 | Mistral AI | 600 | 81 | 0.203 | 0.00 | - | 0.0000 |
| k2horizon | K2 Horizon | MBZUAI IFM | 600 | 155 | 0.388 | 0.00 | - | 0.0000 |
| gigachat35u | GigaChat 3.5 Ultra | Sber | 600 | 65 | 0.163 | 0.00 | - | 0.0000 |
| kolibri-1.1 | Kolibri-1.1 | Aleph Alpha | 600 | 0 | - | 0.00 | - | 0.0000 |
| g9v3-39a5b | G9v3 | AI9Stars | 600 | 63 | 0.158 | 0.00 | - | 0.0000 |
| nanbeige-4.3-33b | Nanbeige4.3 | BOSS Zhipin | 600 | 142 | 0.355 | 0.00 | - | 0.0000 |
| raon-1-mini-preview | Raon-1 mini preview | KRAFTON | 600 | 108 | 0.270 | 0.00 | - | 0.0000 |
| luciole23b | Luciole-Instruct-1.1 | OpenLLM France | 600 | 5 | 0.013 | 0.00 | - | 0.0000 |
| kexaone2 | K-EXAONE 2.0 | LG AI Research | 600 | 76 | 0.190 | 0.00 | - | 0.0000 |
| solaropen2 | Solar Open 2 | Upstage | 600 | 96 | 0.240 | 0.00 | - | 0.0000 |
| llmjp41think | LLM-jp-4.1 Thinking | NII (LLM-jp) | 600 | 42 | 0.105 | 0.00 | - | 0.0000 |
| kolibri-1 | Kolibri-1 | Aleph Alpha | 600 | 81 | 0.203 | 0.00 | - | 0.0000 |
| instella-moe-16b-a3b-think | Instella-MoE-16B-A3B-Think | AMD | 600 | 11 | 0.028 | 0.00 | - | 0.0000 |
| sarvam105b | Sarvam 105B | Sarvam AI | 600 | 69 | 0.172 | 0.00 | - | 0.0000 |
| mellum2.1-12b-a2.5b-thinking | Mellum2.1-12B-A2.5B-Thinking | JetBrains | 600 | 64 | 0.160 | 0.00 | - | 0.0000 |
| kexaone25 | K-EXAONE 2.5 | LG AI Research | 600 | 162 | 0.405 | 0.00 | - | 0.0000 |
| joyai-llm-flash | JoyAI-LLM-Flash | JD.com | 600 | 68 | 0.170 | 0.00 | - | 0.0000 |
| axk2 | A.X K2 | SK Telecom | 600 | 109 | 0.273 | 0.00 | - | 0.0000 |
| dots3-note-preview | dots3-note Preview | Xiaohongshu | 600 | 134 | 0.335 | 0.00 | - | 0.0000 |
| kanana2-30b-think | Kanana-2 Thinking | Kakao | 600 | 9 | 0.022 | 0.00 | - | 0.0000 |

`score` is the sum of published per-cell scores; `score/usd` and `usd/cell` are derived from the published `cost` field. An arm with `score/usd = -` spent no recorded cost.

## Per-arm mean score by track

| arm | name | T1_mean | T4_mean | T4-T1 |
| --- | --- | --- | --- | --- |
| joyai-llm-flash | JoyAI-LLM-Flash | 0.150 | 0.230 | 0.080 |
| leanstral-1.5 | Leanstral 1.5 | 0.183 | 0.260 | 0.077 |
| mercury25 | Mercury 2.5 | 0.151 | 0.168 | 0.017 |
| gravity30b | Gravity Preview | 0.060 | 0.070 | 0.010 |
| inkling-2-mini | Inkling 2 Mini | 0.350 | 0.360 | 0.010 |
| mercury-3 | Mercury 3 | 0.410 | 0.407 | -0.003 |
| minimax-m3 | MiniMax-M3 | 0.267 | 0.250 | -0.017 |
| kormo-web-11b | KORMo-Web-11B | 0.017 | 0.000 | -0.017 |
| luciole23b | Luciole-Instruct-1.1 | 0.017 | 0.000 | -0.017 |
| param2-17b-think | Param2 Thinking | 0.023 | 0.000 | -0.023 |
| openpangu-2.0-flash | openPangu-2.0-Flash | 0.257 | 0.230 | -0.027 |
| flint | Flint | 0.230 | 0.200 | -0.030 |
| kanana2-30b-think | Kanana-2 Thinking | 0.030 | 0.000 | -0.030 |
| nanbeige-4.3-33b | Nanbeige4.3 | 0.363 | 0.330 | -0.033 |
| instella-moe-16b-a3b-think | Instella-MoE-16B-A3B-Think | 0.037 | 0.000 | -0.037 |
| k2horizon | K2 Horizon | 0.397 | 0.360 | -0.037 |
| plamo3-prime | PLaMo 3.0 Prime | 0.037 | 0.000 | -0.037 |
| mistral-medium-3.5 | Mistral Medium 3.5 | 0.136 | 0.098 | -0.038 |
| motif3 | Motif 3 | 0.230 | 0.190 | -0.040 |
| llmjp4think | LLM-jp-4 Thinking | 0.047 | 0.000 | -0.047 |
| xing4.0-29b-a4b | Xing4.0 | 0.063 | 0.010 | -0.053 |
| iquest-q1 | IQuest-Q1 | 0.443 | 0.390 | -0.053 |
| muse-glimmer-30b | Muse Glimmer 30B | 0.290 | 0.230 | -0.060 |
| ernie-5.5-flash-preview | ERNIE 5.5 Flash Preview | 0.513 | 0.450 | -0.063 |
| xing4.1-preview | Xing4.1-Preview | 0.403 | 0.340 | -0.063 |
| kexaone2 | K-EXAONE 2.0 | 0.207 | 0.140 | -0.067 |
| raon-1-mini-preview | Raon-1 mini preview | 0.287 | 0.220 | -0.067 |
| laguna-s-2.1 | Laguna S 2.1 | 0.321 | 0.245 | -0.076 |
| openpangu-2.0-pro | openPangu-2.0-Pro | 0.317 | 0.230 | -0.087 |
| hcxseed32t | HyperCLOVA X SEED Think | 0.087 | 0.000 | -0.087 |
| mai-thinking-1 | MAI-Thinking-1 | 0.136 | 0.044 | -0.092 |
| falcon-h1r-7b | Falcon-H1R | 0.097 | 0.000 | -0.097 |
| gigachat35u | GigaChat 3.5 Ultra | 0.187 | 0.090 | -0.097 |
| qwen3.8-27b | Qwen3.8 27B | 0.306 | 0.209 | -0.097 |
| dots3-note-preview | dots3-note Preview | 0.360 | 0.260 | -0.100 |
| lfm25-24b | LFM2.5 | 0.150 | 0.050 | -0.100 |
| ernie-5.1 | ERNIE 5.1 | 0.189 | 0.084 | -0.105 |
| ling-3.2-flash | Ling-3.2-flash | 0.488 | 0.380 | -0.108 |
| solar-mini4 | Solar Mini 4 | 0.217 | 0.107 | -0.110 |
| sarvam105b | Sarvam 105B | 0.200 | 0.090 | -0.110 |
| llmjp41think | LLM-jp-4.1 Thinking | 0.133 | 0.020 | -0.113 |
| minicpm5-2b | MiniCPM5 | 0.123 | 0.010 | -0.113 |
| grok | Grok 4.6 | 0.341 | 0.227 | -0.115 |
| solar-pro4 | Solar Pro 4 | 0.249 | 0.128 | -0.121 |
| seed-2.1-pro | Seed 2.1 Pro | 0.259 | 0.138 | -0.122 |
| gemma-4-31b | Gemma 4 31B | 0.264 | 0.140 | -0.124 |
| qwen3.8-flash | Qwen3.8 Flash | 0.377 | 0.249 | -0.128 |
| beam-1.0 | Beam 1.0 | 0.410 | 0.280 | -0.130 |
| granite-4.2-30b | Granite 4.2 | 0.210 | 0.080 | -0.130 |
| longcat-2.0 | LongCat-2.0 | 0.225 | 0.093 | -0.132 |
| axk2 | A.X K2 | 0.307 | 0.170 | -0.137 |
| maxwell-v1-flash | Maxwell-V1.0-Flash | 0.207 | 0.070 | -0.137 |
| command-a-plus | Command A+ | 0.152 | 0.013 | -0.139 |
| g9v3-39a5b | G9v3 | 0.193 | 0.050 | -0.143 |
| sonnet-5 | Claude Sonnet 5 | 0.424 | 0.280 | -0.144 |
| mellum2.1-12b-a2.5b-thinking | Mellum2.1-12B-A2.5B-Thinking | 0.197 | 0.050 | -0.147 |
| solaropen2 | Solar Open 2 | 0.277 | 0.130 | -0.147 |
| grok47 | Grok 4.7 | 0.366 | 0.218 | -0.149 |
| mimo-v2.6-flash | MiMo V2.6 Flash | 0.380 | 0.231 | -0.149 |
| inkling-small | Inkling-Small | 0.259 | 0.107 | -0.152 |
| longcat-2.5 | LongCat-2.5 | 0.361 | 0.208 | -0.153 |
| kexaone25 | K-EXAONE 2.5 | 0.443 | 0.290 | -0.153 |
| step5-preview | Step 5 Preview | 0.373 | 0.213 | -0.160 |
| minimax-m3.1-flash | MiniMax-M3.1-Flash | 0.344 | 0.178 | -0.166 |
| kimi | Kimi K3 | 0.459 | 0.289 | -0.170 |
| mimo26-0925 | MiMo V2.6 Pro | 0.427 | 0.253 | -0.173 |
| inkling-2-small | Inkling 2 Small | 0.419 | 0.236 | -0.183 |
| ling-3.1-flash-1019 | Ling-3.1-flash-1019 | 0.398 | 0.213 | -0.185 |
| kolibri-1 | Kolibri-1 | 0.250 | 0.060 | -0.190 |
| dsflash41 | DeepSeek V4.1 Flash | 0.445 | 0.244 | -0.201 |
| hy4-flash | Hy4 flash | 0.437 | 0.236 | -0.202 |
| mistral-large-4-1029 | Mistral Large 4 | 0.390 | 0.187 | -0.203 |
| deepseek-v4-pro | DeepSeek V4 Pro | 0.435 | 0.231 | -0.204 |
| muse-ember | Muse Ember | 0.488 | 0.280 | -0.208 |
| deepseek-v4.1-flash-1017 | DeepSeek V4.1 Flash 1017 | 0.467 | 0.253 | -0.213 |
| hy4 | Hy4 | 0.493 | 0.276 | -0.218 |
| hy4-preview | Hy4 preview | 0.483 | 0.262 | -0.220 |
| muse | Muse Spark 1.3 | 0.456 | 0.236 | -0.220 |
| qwen3.8-max | Qwen3.8 Max | 0.501 | 0.280 | -0.221 |
| muse-spark-open | Muse Spark Open | 0.353 | 0.124 | -0.228 |
| glm-5.3-flash | GLM 5.3 Flash | 0.422 | 0.191 | -0.231 |
| qwen4-max | Qwen4 Max | 0.509 | 0.271 | -0.238 |
| gemini-3.8-flash | Gemini 3.8 Flash | 0.451 | 0.209 | -0.242 |
| inkling | Inkling | 0.243 | 0.000 | -0.243 |
| glm53 | GLM 5.3 | 0.480 | 0.236 | -0.244 |
| nemotron-3-ultra-math-rl | Nemotron-3-Labs-Ultra-Math-RL | 0.357 | 0.110 | -0.247 |
| kimi-k3.1-pro | Kimi K3.1 Pro | 0.552 | 0.293 | -0.259 |
| muse-wonder | Muse Wonder | 0.595 | 0.320 | -0.275 |
| haiku-5-5 | Claude Haiku 5.5 | 0.603 | 0.324 | -0.278 |
| opus-5 | Claude Opus 5 | 0.616 | 0.329 | -0.287 |
| luna6 | GPT-6 Luna | 0.517 | 0.227 | -0.291 |
| gemini-4-argon | Gemini 4 Argon | 0.672 | 0.369 | -0.303 |
| fable-5-1 | Claude Fable 5.1 | 0.699 | 0.382 | -0.316 |
| terra | GPT-5.6 Terra | 0.589 | 0.262 | -0.327 |
| sol | GPT-5.6 Sol | 0.640 | 0.311 | -0.329 |
| sonnet-5-5 | Claude Sonnet 5.5 | 0.725 | 0.396 | -0.330 |
| nemotron35-super-vl | Nemotron 3.5 Super VL | 0.430 | 0.100 | -0.330 |
| sol6 | GPT-6 Sol | 0.659 | 0.311 | -0.348 |
| opus-5-5 | Claude Opus 5.5 | 0.755 | 0.400 | -0.355 |
| gemini-4-hydrogen | Gemini 4 Hydrogen | 0.709 | 0.347 | -0.363 |
| gemini-4-carbon | Gemini 4 Carbon | 0.762 | 0.391 | -0.371 |
| fable-5-2 | Claude Fable 5.2 | 0.832 | 0.449 | -0.383 |
| terra61 | GPT-6.1 Terra | 0.704 | 0.316 | -0.388 |
| gemini-4-neon | Gemini 4 Neon | 0.787 | 0.396 | -0.392 |
| astra62 | GPT-6.2 Astra | 0.841 | 0.444 | -0.397 |
| astra | GPT-6 Astra | 0.753 | 0.351 | -0.402 |
| sol62 | GPT-6.2 Sol | 0.811 | 0.409 | -0.402 |
| sol61 | GPT-6.1 Sol | 0.763 | 0.351 | -0.412 |
| kolibri-1.1 | Kolibri-1.1 | - | - | - |

Means are over cells that carry a score; `measure_excluded` cells are null and are ignored by the mean. A non-zero `T4-T1` means the two tracks are not the same capability.

> Read-only analysis of the public MathBench dataset. It does not judge benchmark internals and is not a criticism of the benchmark; `measure_excluded` and `context_exhausted` are harness/infrastructure signals, not model capability. Numbers are a point-in-time snapshot and the site changes.
