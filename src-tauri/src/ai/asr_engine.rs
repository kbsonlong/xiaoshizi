use anyhow::{anyhow, Result};
use sherpa_rs::sherpa_rs_sys as sherpa;
use std::ffi::{CStr, CString};
use std::ptr;

pub struct Zipformer2CtcOnlineRecognizer {
    recognizer: *const sherpa::SherpaOnnxOnlineRecognizer,
    model_path: CString,
    tokens_path: CString,
    provider: CString,
    decoding_method: CString,
    model_type: CString,
    hotwords_file: CString,
    rule_fsts: CString,
    rule_fars: CString,
    ctc_fst_graph: CString,
}

impl Zipformer2CtcOnlineRecognizer {
    pub fn new(model_path: &str, tokens_path: &str) -> Result<Self> {
        let model_path = CString::new(model_path)?;
        let tokens_path = CString::new(tokens_path)?;
        let provider = CString::new("cpu")?;
        let decoding_method = CString::new("greedy_search")?;
        let model_type = CString::new("zipformer2_ctc")?;
        let hotwords_file = CString::new("")?;
        let rule_fsts = CString::new("")?;
        let rule_fars = CString::new("")?;
        let ctc_fst_graph = CString::new("")?;

        let model_config = sherpa::SherpaOnnxOnlineModelConfig {
            transducer: sherpa::SherpaOnnxOnlineTransducerModelConfig {
                encoder: ptr::null(),
                decoder: ptr::null(),
                joiner: ptr::null(),
            },
            paraformer: sherpa::SherpaOnnxOnlineParaformerModelConfig {
                encoder: ptr::null(),
                decoder: ptr::null(),
            },
            zipformer2_ctc: sherpa::SherpaOnnxOnlineZipformer2CtcModelConfig {
                model: model_path.as_ptr(),
            },
            tokens: tokens_path.as_ptr(),
            num_threads: 2,
            provider: provider.as_ptr(),
            debug: 0,
            model_type: model_type.as_ptr(),
            modeling_unit: ptr::null(),
            bpe_vocab: ptr::null(),
            tokens_buf: ptr::null(),
            tokens_buf_size: 0,
            nemo_ctc: sherpa::SherpaOnnxOnlineNemoCtcModelConfig { model: ptr::null() },
        };

        let recognizer_config = sherpa::SherpaOnnxOnlineRecognizerConfig {
            feat_config: sherpa::SherpaOnnxFeatureConfig {
                sample_rate: 16000,
                feature_dim: 80,
            },
            model_config,
            decoding_method: decoding_method.as_ptr(),
            max_active_paths: 4,
            enable_endpoint: 1,
            rule1_min_trailing_silence: 1.2,
            rule2_min_trailing_silence: 0.8,
            rule3_min_utterance_length: 10.0,
            hotwords_file: hotwords_file.as_ptr(),
            hotwords_score: 1.5,
            ctc_fst_decoder_config: sherpa::SherpaOnnxOnlineCtcFstDecoderConfig {
                graph: ctc_fst_graph.as_ptr(),
                max_active: 3000,
            },
            rule_fsts: rule_fsts.as_ptr(),
            rule_fars: rule_fars.as_ptr(),
            blank_penalty: 0.0,
            hotwords_buf: ptr::null(),
            hotwords_buf_size: 0,
            hr: sherpa::SherpaOnnxHomophoneReplacerConfig {
                dict_dir: ptr::null(),
                lexicon: ptr::null(),
                rule_fsts: ptr::null(),
            },
        };

        let recognizer = unsafe { sherpa::SherpaOnnxCreateOnlineRecognizer(&recognizer_config) };
        if recognizer.is_null() {
            return Err(anyhow!(
                "创建 ASR 识别器失败，请检查模型文件是否存在且匹配 zipformer2-ctc"
            ));
        }

        Ok(Self {
            recognizer,
            model_path,
            tokens_path,
            provider,
            decoding_method,
            model_type,
            hotwords_file,
            rule_fsts,
            rule_fars,
            ctc_fst_graph,
        })
    }

    pub fn create_stream(&self) -> *const sherpa::SherpaOnnxOnlineStream {
        unsafe { sherpa::SherpaOnnxCreateOnlineStream(self.recognizer) }
    }

    pub fn destroy_stream(&self, stream: *const sherpa::SherpaOnnxOnlineStream) {
        unsafe { sherpa::SherpaOnnxDestroyOnlineStream(stream) }
    }

    pub fn accept_waveform(&self, stream: *const sherpa::SherpaOnnxOnlineStream, sample_rate: i32, samples: &[f32]) {
        unsafe {
            sherpa::SherpaOnnxOnlineStreamAcceptWaveform(
                stream,
                sample_rate,
                samples.as_ptr(),
                samples.len().try_into().unwrap_or(0),
            );
        }
    }

    pub fn decode_until_not_ready(&self, stream: *const sherpa::SherpaOnnxOnlineStream) {
        unsafe {
            while sherpa::SherpaOnnxIsOnlineStreamReady(self.recognizer, stream) == 1 {
                sherpa::SherpaOnnxDecodeOnlineStream(self.recognizer, stream);
            }
        }
    }

    pub fn get_result_text(&self, stream: *const sherpa::SherpaOnnxOnlineStream) -> String {
        unsafe {
            let json_ptr = sherpa::SherpaOnnxGetOnlineStreamResultAsJson(self.recognizer, stream);
            if json_ptr.is_null() {
                return String::new();
            }

            let json = CStr::from_ptr(json_ptr).to_string_lossy().into_owned();
            sherpa::SherpaOnnxDestroyOnlineStreamResultJson(json_ptr);

            let value: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
            value
                .get("text")
                .and_then(|item| item.as_str())
                .unwrap_or_default()
                .to_string()
        }
    }

    pub fn is_endpoint(&self, stream: *const sherpa::SherpaOnnxOnlineStream) -> bool {
        unsafe { sherpa::SherpaOnnxOnlineStreamIsEndpoint(self.recognizer, stream) == 1 }
    }

    pub fn reset_stream(&self, stream: *const sherpa::SherpaOnnxOnlineStream) {
        unsafe { sherpa::SherpaOnnxOnlineStreamReset(self.recognizer, stream) }
    }

    pub fn input_finished(&self, stream: *const sherpa::SherpaOnnxOnlineStream) {
        unsafe { sherpa::SherpaOnnxOnlineStreamInputFinished(stream) }
    }
}

unsafe impl Send for Zipformer2CtcOnlineRecognizer {}
unsafe impl Sync for Zipformer2CtcOnlineRecognizer {}

impl Drop for Zipformer2CtcOnlineRecognizer {
    fn drop(&mut self) {
        unsafe {
            sherpa::SherpaOnnxDestroyOnlineRecognizer(self.recognizer);
        }
    }
}
