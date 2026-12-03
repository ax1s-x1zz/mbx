# MathBench report

`source: /tmp/opencode/cells-dec.json · 74489031 bytes · sha256 afb6992a1135f033 · 81200 cells · 116 arms · 700 items`

## Overview

| metric | value |
| --- | --- |
| cells | 81,200 |
| arms (models) | 116 |
| items (questions) | 700 |
| tracks | T1, T4 |
| total cost (USD) | 161689.49 |
| total output tokens | 10,033,178,985 |
| total reasoning tokens | 6,660,441,877 |
| tool calls | 3,608,875 |
| tool errors | 375,711 |
| tool timeouts | 163,559 |

## Status distribution

| status | cells | pct |
| --- | --- | --- |
| done | 57,253 | 70.5 |
| measure_excluded | 18,679 | 23.0 |
| context_exhausted | 4,461 | 5.5 |
| model_context_limit | 376 | 0.5 |
| (null) | 331 | 0.4 |
| refused | 98 | 0.1 |
| harness_invalid | 2 | 0.0 |

## Class distribution

| klass | cells | pct |
| --- | --- | --- |
| wrong | 42,873 | 52.8 |
| full | 19,217 | 23.7 |
| excluded | 18,679 | 23.0 |
| na | 331 | 0.4 |
| refused | 98 | 0.1 |
| void | 2 | 0.0 |

## Track distribution

| track | label | cells | pct |
| --- | --- | --- | --- |
| T1 | 단답형 | 52,200 | 64.3 |
| T4 | Lean형 | 29,000 | 35.7 |

## By class (klass)

| klass | cells | pct |
| --- | --- | --- |
| wrong | 42,873 | 52.8 |
| full | 19,217 | 23.7 |
| excluded | 18,679 | 23.0 |
| na | 331 | 0.4 |
| refused | 98 | 0.1 |
| void | 2 | 0.0 |

## By status

| status | cells | pct |
| --- | --- | --- |
| done | 57,253 | 70.5 |
| measure_excluded | 18,679 | 23.0 |
| context_exhausted | 4,461 | 5.5 |
| model_context_limit | 376 | 0.5 |
| (null) | 331 | 0.4 |
| refused | 98 | 0.1 |
| harness_invalid | 2 | 0.0 |

## Capability vs infrastructure

| bucket | cells | pct |
| --- | --- | --- |
| infrastructure (excluded / context / harness) | 23,518 | 29.0 |
| measured outcomes (done / refused / pending) | 57,682 | 71.0 |

`infrastructure` cells did not measure model capability; counting them as wrong understates capability and overstates harness robustness.

## Failed tool calls

| metric | value |
| --- | --- |
| cells with failed calls | 9,899 |
| share of cells (pct) | 12.2 |
| failed calls (total) | 176,157 |
| failed-call wall time (h) | 2079.7 |
| failed-call cost (USD) | 146341.22 |

`failed_calls` counts tool calls that did not return, as published. These are harness/tooling events, not model capability, and their cost produces no answer.

## Per-arm cost efficiency

| arm | name | vendor | cells | score | mean | cost_usd | score/usd | usd/cell |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| hy4-flash | Hy4 flash | Tencent | 700 | 217 | 0.310 | 11.14 | 19.478 | 0.0159 |
| plamo3-prime | PLaMo 3.0 Prime | Preferred Networks | 700 | 14 | 0.023 | 4.44 | 3.152 | 0.0063 |
| mercury-3 | Mercury 3 | Inception | 700 | 177 | 0.407 | 65.09 | 2.719 | 0.0930 |
| mercury25 | Mercury 2.5 | Inception | 700 | 67 | 0.154 | 25.30 | 2.648 | 0.0361 |
| midm-k-3.0-pro-preview | Mi:dm K 3.0 Pro preview | KT | 700 | 52 | 0.130 | 20.74 | 2.507 | 0.0296 |
| muse-glimmer-30b | Muse Glimmer 30B | Meta | 700 | 110 | 0.275 | 71.70 | 1.534 | 0.1024 |
| mimo-v2.6-flash | MiMo V2.6 Flash | Xiaomi | 700 | 193 | 0.321 | 135.01 | 1.429 | 0.1929 |
| qwen3.8-flash | Qwen3.8 Flash | Alibaba | 700 | 198 | 0.329 | 143.15 | 1.383 | 0.2045 |
| luna6 | GPT-6 Luna | OpenAI | 700 | 245 | 0.350 | 196.39 | 1.248 | 0.2806 |
| deepseek-v4.1-flash-1017 | DeepSeek V4.1 Flash 1017 | DeepSeek | 700 | 232 | 0.331 | 212.85 | 1.090 | 0.3041 |
| laguna-s-2.1 | Laguna S 2.1 | Poolside | 700 | 123 | 0.302 | 113.89 | 1.080 | 0.1627 |
| dsflash41 | DeepSeek V4.1 Flash | DeepSeek | 700 | 222 | 0.317 | 231.14 | 0.960 | 0.3302 |
| solar-mini4 | Solar Mini 4 | Upstage | 700 | 105 | 0.174 | 112.46 | 0.934 | 0.1607 |
| solar-pro4 | Solar Pro 4 | Upstage | 700 | 113 | 0.209 | 128.56 | 0.879 | 0.1837 |
| hy4 | Hy4 | Tencent | 700 | 247 | 0.353 | 282.07 | 0.876 | 0.4030 |
| sol62 | GPT-6.2 Sol | OpenAI | 700 | 416 | 0.594 | 512.06 | 0.812 | 0.7315 |
| terra61 | GPT-6.1 Terra | OpenAI | 700 | 337 | 0.481 | 439.71 | 0.766 | 0.6282 |
| sol61 | GPT-6.1 Sol | OpenAI | 700 | 372 | 0.531 | 536.49 | 0.693 | 0.7664 |
| ernie-5.5-flash-preview | ERNIE 5.5 Flash Preview | Baidu | 700 | 199 | 0.497 | 296.05 | 0.672 | 0.4229 |
| inkling-2-mini | Inkling 2 Mini | Thinking Machines Lab | 700 | 141 | 0.352 | 235.83 | 0.598 | 0.3369 |
| minimax-m3.1-flash | MiniMax-M3.1-Flash | MiniMax | 700 | 168 | 0.279 | 295.05 | 0.569 | 0.4215 |
| mimo26-0925 | MiMo V2.6 Pro | Xiaomi | 700 | 217 | 0.310 | 390.93 | 0.555 | 0.5585 |
| muse-ember | Muse Ember | Meta | 700 | 246 | 0.351 | 452.76 | 0.543 | 0.6468 |
| nemotron35-lightning | Nemotron 3.5 Lightning | NVIDIA | 700 | 61 | 0.152 | 116.27 | 0.525 | 0.1661 |
| glm-5.3-flash | GLM 5.3 Flash | Z.ai | 700 | 201 | 0.334 | 465.18 | 0.432 | 0.6645 |
| inkling-small | Inkling-Small | Thinking Machines Lab | 700 | 121 | 0.201 | 295.23 | 0.410 | 0.4218 |
| inkling-2-small | Inkling 2 Small | Thinking Machines Lab | 700 | 210 | 0.300 | 524.16 | 0.401 | 0.7488 |
| longcat-2.5 | LongCat-2.5 | Meituan | 700 | 178 | 0.303 | 478.02 | 0.372 | 0.6829 |
| longcat-2.0 | LongCat-2.0 | Meituan | 700 | 105 | 0.175 | 288.85 | 0.364 | 0.4126 |
| hy4-preview | Hy4 preview | Tencent | 700 | 242 | 0.346 | 715.79 | 0.338 | 1.0226 |
| mistral-large-4-1029 | Mistral Large 4 | Mistral AI | 700 | 186 | 0.310 | 666.33 | 0.279 | 0.9519 |
| step5-preview | Step 5 Preview | StepFun | 700 | 188 | 0.312 | 693.72 | 0.271 | 0.9910 |
| haiku-5-5 | Claude Haiku 5.5 | Anthropic | 700 | 299 | 0.427 | 1143.36 | 0.262 | 1.6334 |
| astra62 | GPT-6.2 Astra | OpenAI | 700 | 445 | 0.636 | 1716.46 | 0.259 | 2.4521 |
| sol6 | GPT-6 Sol | OpenAI | 700 | 317 | 0.453 | 1249.72 | 0.254 | 1.7853 |
| command-a-plus | Command A+ | Cohere | 700 | 60 | 0.100 | 243.72 | 0.246 | 0.3482 |
| minimax-m3 | MiniMax-M3 | MiniMax | 700 | 105 | 0.263 | 472.85 | 0.222 | 0.6755 |
| ernie-5.1 | ERNIE 5.1 | Baidu | 700 | 90 | 0.149 | 412.10 | 0.218 | 0.5887 |
| deepseek-v4-pro | DeepSeek V4 Pro | DeepSeek | 700 | 215 | 0.307 | 1034.79 | 0.208 | 1.4783 |
| gemini-3.8-flash | Gemini 3.8 Flash | Google | 700 | 216 | 0.309 | 1075.76 | 0.201 | 1.5368 |
| step5 | Step 5 | StepFun | 700 | 238 | 0.349 | 1574.42 | 0.151 | 2.2492 |
| ergo-1.0 | Ergo 1.0 | Amazon | 700 | 250 | 0.359 | 1801.09 | 0.139 | 2.5730 |
| astra | GPT-6 Astra | OpenAI | 700 | 368 | 0.526 | 2684.81 | 0.137 | 3.8354 |
| glm54 | GLM 5.4 | Z.ai | 700 | 104 | 0.441 | 760.78 | 0.137 | 1.0868 |
| qwen4-max | Qwen4 Max | Alibaba | 700 | 252 | 0.360 | 2019.52 | 0.125 | 2.8850 |
| muse-spark-open | Muse Spark Open | Meta | 700 | 162 | 0.269 | 1323.44 | 0.122 | 1.8906 |
| mai-thinking-1 | MAI-Thinking-1 | Microsoft | 700 | 61 | 0.101 | 519.11 | 0.118 | 0.7416 |
| gemini-4-hydrogen | Gemini 4 Hydrogen | Google | 700 | 347 | 0.496 | 3140.25 | 0.111 | 4.4861 |
| terra | GPT-5.6 Terra | OpenAI | 700 | 280 | 0.400 | 2909.03 | 0.096 | 4.1558 |
| sol | GPT-5.6 Sol | OpenAI | 700 | 310 | 0.443 | 3501.07 | 0.089 | 5.0015 |
| muse | Muse Spark 1.3 | Meta | 700 | 223 | 0.319 | 2651.29 | 0.084 | 3.7876 |
| gemini-4-argon | Gemini 4 Argon | Google | 700 | 338 | 0.483 | 4054.38 | 0.083 | 5.7920 |
| kimi-k3.1-pro | Kimi K3.1 Pro | Moonshot | 700 | 273 | 0.390 | 3979.06 | 0.069 | 5.6844 |
| qwen3.8-max | Qwen3.8 Max | Alibaba | 700 | 251 | 0.359 | 3988.17 | 0.063 | 5.6974 |
| gemini-4-neon | Gemini 4 Neon | Google | 700 | 399 | 0.570 | 6379.71 | 0.063 | 9.1139 |
| seed-2.1-pro | Seed 2.1 Pro | ByteDance | 700 | 128 | 0.213 | 2166.60 | 0.059 | 3.0951 |
| opus-5-5 | Claude Opus 5.5 | Anthropic | 700 | 383 | 0.547 | 6588.98 | 0.058 | 9.4128 |
| gemini-4-carbon | Gemini 4 Carbon | Google | 700 | 388 | 0.555 | 6906.49 | 0.056 | 9.8664 |
| inkling | Inkling | Thinking Machines Lab | 700 | 91 | 0.151 | 1640.11 | 0.055 | 2.3430 |
| mistral-medium-3.5 | Mistral Medium 3.5 | Mistral AI | 700 | 73 | 0.121 | 1329.11 | 0.055 | 1.8987 |
| grok | Grok 4.6 | xAI | 700 | 179 | 0.297 | 3279.13 | 0.055 | 4.6845 |
| qwen3.8-27b | Qwen3.8 27B | Alibaba | 700 | 153 | 0.269 | 2824.21 | 0.054 | 4.0346 |
| glm53 | GLM 5.3 | Z.ai | 700 | 232 | 0.331 | 4907.51 | 0.047 | 7.0107 |
| opus-5 | Claude Opus 5 | Anthropic | 700 | 305 | 0.436 | 6620.92 | 0.046 | 9.4585 |
| sonnet-5-5 | Claude Sonnet 5.5 | Anthropic | 700 | 364 | 0.520 | 8241.98 | 0.044 | 11.7743 |
| fable-5-2 | Claude Fable 5.2 | Anthropic | 700 | 441 | 0.630 | 12304.17 | 0.036 | 17.5774 |
| sonnet-5 | Claude Sonnet 5 | Anthropic | 700 | 222 | 0.317 | 6450.44 | 0.034 | 9.2149 |
| fable-5-1 | Claude Fable 5.1 | Anthropic | 700 | 349 | 0.499 | 11565.13 | 0.030 | 16.5216 |
| kimi | Kimi K3 | Moonshot | 700 | 237 | 0.339 | 8364.92 | 0.028 | 11.9499 |
| grok47 | Grok 4.7 | xAI | 700 | 186 | 0.309 | 6906.94 | 0.027 | 9.8671 |
| muse-wonder | Muse Wonder | Meta | 700 | 295 | 0.421 | 13801.62 | 0.021 | 19.7166 |
| param2-17b-think | Param2 Thinking | BharatGen | 700 | 7 | 0.018 | 0.00 | - | 0.0000 |
| kolibri-1 | Kolibri-1 | Aleph Alpha | 700 | 81 | 0.203 | 0.00 | - | 0.0000 |
| kexaone2 | K-EXAONE 2.0 | LG AI Research | 700 | 76 | 0.190 | 0.00 | - | 0.0000 |
| openpangu-2.0-pro | openPangu-2.0-Pro | Huawei | 700 | 118 | 0.295 | 0.00 | - | 0.0000 |
| flint | Flint | Recursive | 700 | 89 | 0.223 | 0.00 | - | 0.0000 |
| ling-3.2-flash | Ling-3.2-flash | inclusionAI | 700 | 185 | 0.463 | 0.00 | - | 0.0000 |
| llmjp4think | LLM-jp-4 Thinking | NII (LLM-jp) | 700 | 14 | 0.035 | 0.00 | - | 0.0000 |
| maxwell-v1-flash | Maxwell-V1.0-Flash | Maxwell | 700 | 69 | 0.172 | 0.00 | - | 0.0000 |
| gigachat35u | GigaChat 3.5 Ultra | Sber | 700 | 65 | 0.163 | 0.00 | - | 0.0000 |
| k2horizon | K2 Horizon | MBZUAI IFM | 700 | 155 | 0.388 | 0.00 | - | 0.0000 |
| nanbeige-4.3-33b | Nanbeige4.3 | BOSS Zhipin | 700 | 142 | 0.355 | 0.00 | - | 0.0000 |
| kolibri-1.1 | Kolibri-1.1 | Aleph Alpha | 700 | 103 | 0.258 | 0.00 | - | 0.0000 |
| gigachat4-708b | GigaChat 4 708B | Sber | 700 | 131 | 0.328 | 0.00 | - | 0.0000 |
| nemotron-3-ultra-math-rl | Nemotron-3-Labs-Ultra-Math-RL | NVIDIA | 700 | 118 | 0.295 | 0.00 | - | 0.0000 |
| kormo-web-11b | KORMo-Web-11B | KAIST MLP Lab | 700 | 5 | 0.013 | 0.00 | - | 0.0000 |
| joyai-llm-flash | JoyAI-LLM-Flash | JD.com | 700 | 68 | 0.170 | 0.00 | - | 0.0000 |
| raon-1-mini-preview | Raon-1 mini preview | KRAFTON | 700 | 108 | 0.270 | 0.00 | - | 0.0000 |
| instella-moe-16b-a3b-think | Instella-MoE-16B-A3B-Think | AMD | 700 | 11 | 0.028 | 0.00 | - | 0.0000 |
| dots3-note-preview | dots3-note Preview | Xiaohongshu | 700 | 134 | 0.335 | 0.00 | - | 0.0000 |
| raon-1-mini | Raon-1 mini | KRAFTON | 700 | 113 | 0.282 | 0.00 | - | 0.0000 |
| sarvam105b | Sarvam 105B | Sarvam AI | 700 | 69 | 0.172 | 0.00 | - | 0.0000 |
| luciole23b | Luciole-Instruct-1.1 | OpenLLM France | 700 | 5 | 0.013 | 0.00 | - | 0.0000 |
| leanstral-1.5 | Leanstral 1.5 | Mistral AI | 700 | 81 | 0.203 | 0.00 | - | 0.0000 |
| kanana2-30b-think | Kanana-2 Thinking | Kakao | 700 | 9 | 0.022 | 0.00 | - | 0.0000 |
| falcon-h1r-7b | Falcon-H1R | TII | 700 | 29 | 0.072 | 0.00 | - | 0.0000 |
| minicpm5-2b | MiniCPM5 | ModelBest | 700 | 38 | 0.095 | 0.00 | - | 0.0000 |
| nemotron35-super-vl | Nemotron 3.5 Super VL | NVIDIA | 700 | 139 | 0.347 | 0.00 | - | 0.0000 |
| solaropen2 | Solar Open 2 | Upstage | 700 | 96 | 0.240 | 0.00 | - | 0.0000 |
| openpangu-2.0-flash | openPangu-2.0-Flash | Huawei | 700 | 100 | 0.250 | 0.00 | - | 0.0000 |
| xing4.1-preview | Xing4.1-Preview | China Telecom | 700 | 155 | 0.388 | 0.00 | - | 0.0000 |
| gemma-4-31b | Gemma 4 31B | Google | 700 | 94 | 0.235 | 0.00 | - | 0.0000 |
| kexaone25 | K-EXAONE 2.5 | LG AI Research | 700 | 159 | 0.395 | 0.00 | - | 0.0000 |
| iquest-q1 | IQuest-Q1 | IQuest | 700 | 172 | 0.430 | 0.00 | - | 0.0000 |
| axk2 | A.X K2 | SK Telecom | 700 | 109 | 0.273 | 0.00 | - | 0.0000 |
| gravity30b | Gravity Preview | Trillion Labs | 700 | 25 | 0.062 | 0.00 | - | 0.0000 |
| g9v3-39a5b | G9v3 | AI9Stars | 700 | 63 | 0.158 | 0.00 | - | 0.0000 |
| hcxseed32t | HyperCLOVA X SEED Think | NAVER Cloud | 700 | 26 | 0.065 | 0.00 | - | 0.0000 |
| granite-4.2-30b | Granite 4.2 | IBM | 700 | 71 | 0.177 | 0.00 | - | 0.0000 |
| flint-v1.1 | Flint 1.1 | Recursive | 700 | 38 | 0.149 | 0.00 | - | 0.0000 |
| lfm25-24b | LFM2.5 | Liquid AI | 700 | 50 | 0.125 | 0.00 | - | 0.0000 |
| xing4.0-29b-a4b | Xing4.0 | China Telecom | 700 | 20 | 0.050 | 0.00 | - | 0.0000 |
| mellum2.1-12b-a2.5b-thinking | Mellum2.1-12B-A2.5B-Thinking | JetBrains | 700 | 64 | 0.160 | 0.00 | - | 0.0000 |
| motif3 | Motif 3 | Motif Technologies | 700 | 88 | 0.220 | 0.00 | - | 0.0000 |
| llmjp41think | LLM-jp-4.1 Thinking | NII (LLM-jp) | 700 | 42 | 0.105 | 0.00 | - | 0.0000 |
| beam-1.0 | Beam 1.0 | Reflection AI | 700 | 151 | 0.378 | 0.00 | - | 0.0000 |

`score` is the sum of published per-cell scores; `score/usd` and `usd/cell` are derived from the published `cost` field. An arm with `score/usd = -` spent no recorded cost.

## Per-arm mean score by track

| arm | name | T1_mean | T4_mean | T4-T1 |
| --- | --- | --- | --- | --- |
| glm54 | GLM 5.4 | 0.437 | 0.600 | 0.163 |
| joyai-llm-flash | JoyAI-LLM-Flash | 0.150 | 0.230 | 0.080 |
| leanstral-1.5 | Leanstral 1.5 | 0.183 | 0.260 | 0.077 |
| mercury25 | Mercury 2.5 | 0.150 | 0.168 | 0.018 |
| gravity30b | Gravity Preview | 0.060 | 0.070 | 0.010 |
| inkling-2-mini | Inkling 2 Mini | 0.350 | 0.360 | 0.010 |
| gigachat4-708b | GigaChat 4 708B | 0.327 | 0.330 | 0.003 |
| mercury-3 | Mercury 3 | 0.407 | 0.407 | 0.001 |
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
| mistral-medium-3.5 | Mistral Medium 3.5 | 0.135 | 0.098 | -0.037 |
| flint-v1.1 | Flint 1.1 | 0.160 | 0.122 | -0.039 |
| motif3 | Motif 3 | 0.230 | 0.190 | -0.040 |
| llmjp4think | LLM-jp-4 Thinking | 0.047 | 0.000 | -0.047 |
| xing4.0-29b-a4b | Xing4.0 | 0.063 | 0.010 | -0.053 |
| iquest-q1 | IQuest-Q1 | 0.443 | 0.390 | -0.053 |
| muse-glimmer-30b | Muse Glimmer 30B | 0.290 | 0.230 | -0.060 |
| ernie-5.5-flash-preview | ERNIE 5.5 Flash Preview | 0.513 | 0.450 | -0.063 |
| xing4.1-preview | Xing4.1-Preview | 0.403 | 0.340 | -0.063 |
| kexaone2 | K-EXAONE 2.0 | 0.207 | 0.140 | -0.067 |
| raon-1-mini-preview | Raon-1 mini preview | 0.287 | 0.220 | -0.067 |
| raon-1-mini | Raon-1 mini | 0.300 | 0.230 | -0.070 |
| laguna-s-2.1 | Laguna S 2.1 | 0.321 | 0.245 | -0.076 |
| openpangu-2.0-pro | openPangu-2.0-Pro | 0.317 | 0.230 | -0.087 |
| hcxseed32t | HyperCLOVA X SEED Think | 0.087 | 0.000 | -0.087 |
| mai-thinking-1 | MAI-Thinking-1 | 0.135 | 0.044 | -0.091 |
| falcon-h1r-7b | Falcon-H1R | 0.097 | 0.000 | -0.097 |
| gigachat35u | GigaChat 3.5 Ultra | 0.187 | 0.090 | -0.097 |
| qwen3.8-27b | Qwen3.8 27B | 0.302 | 0.203 | -0.099 |
| dots3-note-preview | dots3-note Preview | 0.360 | 0.260 | -0.100 |
| lfm25-24b | LFM2.5 | 0.150 | 0.050 | -0.100 |
| sonnet-5 | Claude Sonnet 5 | 0.353 | 0.252 | -0.101 |
| ernie-5.1 | ERNIE 5.1 | 0.188 | 0.084 | -0.103 |
| solar-mini4 | Solar Mini 4 | 0.215 | 0.107 | -0.108 |
| ling-3.2-flash | Ling-3.2-flash | 0.490 | 0.380 | -0.110 |
| sarvam105b | Sarvam 105B | 0.200 | 0.090 | -0.110 |
| grok | Grok 4.6 | 0.339 | 0.227 | -0.112 |
| llmjp41think | LLM-jp-4.1 Thinking | 0.133 | 0.020 | -0.113 |
| minicpm5-2b | MiniCPM5 | 0.123 | 0.010 | -0.113 |
| step5 | Step 5 | 0.389 | 0.273 | -0.116 |
| solar-pro4 | Solar Pro 4 | 0.247 | 0.128 | -0.119 |
| seed-2.1-pro | Seed 2.1 Pro | 0.257 | 0.138 | -0.120 |
| kimi | Kimi K3 | 0.382 | 0.260 | -0.122 |
| gemma-4-31b | Gemma 4 31B | 0.267 | 0.140 | -0.127 |
| mimo26-0925 | MiMo V2.6 Pro | 0.356 | 0.228 | -0.128 |
| qwen3.8-flash | Qwen3.8 Flash | 0.377 | 0.249 | -0.128 |
| beam-1.0 | Beam 1.0 | 0.410 | 0.280 | -0.130 |
| granite-4.2-30b | Granite 4.2 | 0.210 | 0.080 | -0.130 |
| longcat-2.0 | LongCat-2.0 | 0.223 | 0.093 | -0.130 |
| axk2 | A.X K2 | 0.307 | 0.170 | -0.137 |
| maxwell-v1-flash | Maxwell-V1.0-Flash | 0.207 | 0.070 | -0.137 |
| inkling-2-small | Inkling 2 Small | 0.349 | 0.212 | -0.137 |
| command-a-plus | Command A+ | 0.151 | 0.013 | -0.137 |
| kexaone25 | K-EXAONE 2.5 | 0.429 | 0.290 | -0.139 |
| mimo-v2.6-flash | MiMo V2.6 Flash | 0.374 | 0.231 | -0.143 |
| g9v3-39a5b | G9v3 | 0.193 | 0.050 | -0.143 |
| grok47 | Grok 4.7 | 0.363 | 0.218 | -0.146 |
| mellum2.1-12b-a2.5b-thinking | Mellum2.1-12B-A2.5B-Thinking | 0.197 | 0.050 | -0.147 |
| midm-k-3.0-pro-preview | Mi:dm K 3.0 Pro preview | 0.167 | 0.020 | -0.147 |
| solaropen2 | Solar Open 2 | 0.277 | 0.130 | -0.147 |
| inkling-small | Inkling-Small | 0.257 | 0.107 | -0.150 |
| dsflash41 | DeepSeek V4.1 Flash | 0.371 | 0.220 | -0.151 |
| longcat-2.5 | LongCat-2.5 | 0.360 | 0.208 | -0.152 |
| hy4-flash | Hy4 flash | 0.364 | 0.212 | -0.152 |
| deepseek-v4-pro | DeepSeek V4 Pro | 0.362 | 0.208 | -0.154 |
| deepseek-v4.1-flash-1017 | DeepSeek V4.1 Flash 1017 | 0.387 | 0.232 | -0.155 |
| muse-ember | Muse Ember | 0.407 | 0.252 | -0.155 |
| step5-preview | Step 5 Preview | 0.370 | 0.213 | -0.157 |
| minimax-m3.1-flash | MiniMax-M3.1-Flash | 0.339 | 0.178 | -0.161 |
| hy4 | Hy4 | 0.411 | 0.248 | -0.163 |
| nemotron35-lightning | Nemotron 3.5 Lightning | 0.193 | 0.030 | -0.163 |
| muse | Muse Spark 1.3 | 0.378 | 0.212 | -0.166 |
| qwen3.8-max | Qwen3.8 Max | 0.418 | 0.252 | -0.166 |
| ergo-1.0 | Ergo 1.0 | 0.418 | 0.252 | -0.166 |
| hy4-preview | Hy4 preview | 0.407 | 0.236 | -0.171 |
| qwen4-max | Qwen4 Max | 0.424 | 0.244 | -0.180 |
| glm53 | GLM 5.3 | 0.398 | 0.212 | -0.186 |
| gemini-3.8-flash | Gemini 3.8 Flash | 0.376 | 0.188 | -0.188 |
| kolibri-1 | Kolibri-1 | 0.250 | 0.060 | -0.190 |
| kimi-k3.1-pro | Kimi K3.1 Pro | 0.460 | 0.264 | -0.196 |
| kolibri-1.1 | Kolibri-1.1 | 0.307 | 0.110 | -0.197 |
| mistral-large-4-1029 | Mistral Large 4 | 0.384 | 0.187 | -0.197 |
| muse-wonder | Muse Wonder | 0.496 | 0.288 | -0.208 |
| haiku-5-5 | Claude Haiku 5.5 | 0.502 | 0.292 | -0.210 |
| opus-5 | Claude Opus 5 | 0.513 | 0.296 | -0.217 |
| luna6 | GPT-6 Luna | 0.431 | 0.204 | -0.227 |
| glm-5.3-flash | GLM 5.3 Flash | 0.419 | 0.191 | -0.228 |
| muse-spark-open | Muse Spark Open | 0.355 | 0.124 | -0.231 |
| gemini-4-argon | Gemini 4 Argon | 0.567 | 0.332 | -0.235 |
| fable-5-1 | Claude Fable 5.1 | 0.584 | 0.344 | -0.240 |
| inkling | Inkling | 0.241 | 0.000 | -0.241 |
| nemotron-3-ultra-math-rl | Nemotron-3-Labs-Ultra-Math-RL | 0.357 | 0.110 | -0.247 |
| sol | GPT-5.6 Sol | 0.533 | 0.280 | -0.253 |
| terra | GPT-5.6 Terra | 0.491 | 0.236 | -0.255 |
| sonnet-5-5 | Claude Sonnet 5.5 | 0.611 | 0.356 | -0.255 |
| sol6 | GPT-6 Sol | 0.549 | 0.280 | -0.269 |
| opus-5-5 | Claude Opus 5.5 | 0.649 | 0.364 | -0.285 |
| gemini-4-hydrogen | Gemini 4 Hydrogen | 0.598 | 0.312 | -0.286 |
| gemini-4-carbon | Gemini 4 Carbon | 0.664 | 0.357 | -0.307 |
| terra61 | GPT-6.1 Terra | 0.591 | 0.284 | -0.307 |
| astra62 | GPT-6.2 Astra | 0.749 | 0.432 | -0.317 |
| sol62 | GPT-6.2 Sol | 0.709 | 0.388 | -0.321 |
| astra | GPT-6 Astra | 0.642 | 0.316 | -0.326 |
| gemini-4-neon | Gemini 4 Neon | 0.687 | 0.360 | -0.327 |
| nemotron35-super-vl | Nemotron 3.5 Super VL | 0.430 | 0.100 | -0.330 |
| fable-5-2 | Claude Fable 5.2 | 0.749 | 0.416 | -0.333 |
| sol61 | GPT-6.1 Sol | 0.651 | 0.316 | -0.335 |

Means are over cells that carry a score; `measure_excluded` cells are null and are ignored by the mean. A non-zero `T4-T1` means the two tracks are not the same capability.

> Read-only analysis of the public MathBench dataset. It does not judge benchmark internals and is not a criticism of the benchmark; `measure_excluded` and `context_exhausted` are harness/infrastructure signals, not model capability. Numbers are a point-in-time snapshot and the site changes.
