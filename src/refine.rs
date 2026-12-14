// ABI generated from the sherpa-onnx 1.12.39 C header. Keep in sync with the bundled DLL.
use std::ffi::{c_char, c_void, CStr, CString};
type P = *const c_char;
type H = *const c_void;
#[repr(C)]
#[derive(Default)]
struct FeatureConfig {
    sample_rate: i32,
    feature_dim: i32,
}
#[repr(C)]
#[derive(Default)]
struct OfflineTransducerModelConfig {
    encoder: P,
    decoder: P,
    joiner: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineParaformerModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineNemoEncDecCtcModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineWhisperModelConfig {
    encoder: P,
    decoder: P,
    language: P,
    task: P,
    tail_paddings: i32,
    enable_token_timestamps: i32,
    enable_segment_timestamps: i32,
}
#[repr(C)]
#[derive(Default)]
struct OfflineTdnnModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineSenseVoiceModelConfig {
    model: P,
    language: P,
    use_itn: i32,
}
#[repr(C)]
#[derive(Default)]
struct OfflineMoonshineModelConfig {
    preprocessor: P,
    encoder: P,
    uncached_decoder: P,
    cached_decoder: P,
    merged_decoder: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineFireRedAsrModelConfig {
    encoder: P,
    decoder: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineDolphinModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineZipformerCtcModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineCanaryModelConfig {
    encoder: P,
    decoder: P,
    src_lang: P,
    tgt_lang: P,
    use_pnc: i32,
}
#[repr(C)]
#[derive(Default)]
struct OfflineWenetCtcModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineOmnilingualAsrCtcModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineMedAsrCtcModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineFunASRNanoModelConfig {
    encoder_adaptor: P,
    llm: P,
    embedding: P,
    tokenizer: P,
    system_prompt: P,
    user_prompt: P,
    max_new_tokens: i32,
    temperature: f32,
    top_p: f32,
    seed: i32,
    language: P,
    itn: i32,
    hotwords: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineFireRedAsrCtcModelConfig {
    model: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineQwen3ASRModelConfig {
    conv_frontend: P,
    encoder: P,
    decoder: P,
    tokenizer: P,
    max_total_len: i32,
    max_new_tokens: i32,
    temperature: f32,
    top_p: f32,
    seed: i32,
    hotwords: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineCohereTranscribeModelConfig {
    encoder: P,
    decoder: P,
    language: P,
    use_punct: i32,
    use_itn: i32,
}
#[repr(C)]
#[derive(Default)]
struct OfflineModelConfig {
    transducer: OfflineTransducerModelConfig,
    paraformer: OfflineParaformerModelConfig,
    nemo_ctc: OfflineNemoEncDecCtcModelConfig,
    whisper: OfflineWhisperModelConfig,
    tdnn: OfflineTdnnModelConfig,
    tokens: P,
    num_threads: i32,
    debug: i32,
    provider: P,
    model_type: P,
    modeling_unit: P,
    bpe_vocab: P,
    telespeech_ctc: P,
    sense_voice: OfflineSenseVoiceModelConfig,
    moonshine: OfflineMoonshineModelConfig,
    fire_red_asr: OfflineFireRedAsrModelConfig,
    dolphin: OfflineDolphinModelConfig,
    zipformer_ctc: OfflineZipformerCtcModelConfig,
    canary: OfflineCanaryModelConfig,
    wenet_ctc: OfflineWenetCtcModelConfig,
    omnilingual: OfflineOmnilingualAsrCtcModelConfig,
    medasr: OfflineMedAsrCtcModelConfig,
    funasr_nano: OfflineFunASRNanoModelConfig,
    fire_red_asr_ctc: OfflineFireRedAsrCtcModelConfig,
    qwen3_asr: OfflineQwen3ASRModelConfig,
    cohere_transcribe: OfflineCohereTranscribeModelConfig,
}
#[repr(C)]
#[derive(Default)]
struct OfflineLMConfig {
    model: P,
    scale: f32,
}
#[repr(C)]
#[derive(Default)]
struct HomophoneReplacerConfig {
    dict_dir: P,
    lexicon: P,
    rule_fsts: P,
}
#[repr(C)]
#[derive(Default)]
struct OfflineRecognizerConfig {
    feat_config: FeatureConfig,
    model_config: OfflineModelConfig,
    lm_config: OfflineLMConfig,
    decoding_method: P,
    max_active_paths: i32,
    hotwords_file: P,
    hotwords_score: f32,
    rule_fsts: P,
    rule_fars: P,
    blank_penalty: f32,
    hr: HomophoneReplacerConfig,
}

#[link(name = "sherpa-onnx-c-api", kind = "raw-dylib")]
extern "C" {
    fn SherpaOnnxCreateOfflineRecognizer(c: *const OfflineRecognizerConfig) -> H;
    fn SherpaOnnxDestroyOfflineRecognizer(r: H);
    fn SherpaOnnxCreateOfflineStream(r: H) -> H;
    fn SherpaOnnxDestroyOfflineStream(s: H);
    fn SherpaOnnxAcceptWaveformOffline(s: H, rate: i32, data: *const f32, n: i32);
    fn SherpaOnnxDecodeOfflineStream(r: H, s: H);
    fn SherpaOnnxGetOfflineStreamResult(s: H) -> *const P;
    fn SherpaOnnxDestroyOfflineRecognizerResult(p: *const P);
}
pub struct Refiner(H);
impl Refiner {
    pub fn new(dir: &str, threads: i32, paths: i32) -> Result<Self, String> {
        let names = [
            "encoder.int8.onnx",
            "decoder.int8.onnx",
            "joiner.int8.onnx",
            "tokens.txt",
        ];
        let files = names.map(|n| format!("{dir}/{n}"));
        if files.iter().any(|f| !std::path::Path::new(f).is_file()) {
            return Err("Missing Parakeet files".into());
        }
        let [e, d, j, t] = files.map(|f| CString::new(f).unwrap());
        let mut c = OfflineRecognizerConfig::default();
        c.feat_config = FeatureConfig {
            sample_rate: 16000,
            feature_dim: if dir == "parakeet" { 128 } else { 80 },
        };
        c.model_config.transducer = OfflineTransducerModelConfig {
            encoder: e.as_ptr(),
            decoder: d.as_ptr(),
            joiner: j.as_ptr(),
        };
        c.model_config.tokens = t.as_ptr();
        c.model_config.num_threads = threads;
        c.model_config.model_type = c"nemo_transducer".as_ptr();
        c.model_config.provider = c"cpu".as_ptr();
        c.decoding_method = if paths > 1 {
            c"modified_beam_search"
        } else {
            c"greedy_search"
        }
        .as_ptr();
        c.max_active_paths = paths;
        let r = unsafe { SherpaOnnxCreateOfflineRecognizer(&c) };
        if r.is_null() {
            Err("Could not load Parakeet".into())
        } else {
            Ok(Self(r))
        }
    }
    pub fn decode(&mut self, data: &[f32]) -> String {
        unsafe {
            let s = SherpaOnnxCreateOfflineStream(self.0);
            if s.is_null() {
                return String::new();
            }
            SherpaOnnxAcceptWaveformOffline(s, 16000, data.as_ptr(), data.len() as i32);
            SherpaOnnxDecodeOfflineStream(self.0, s);
            let p = SherpaOnnxGetOfflineStreamResult(s);
            let mut text = String::new();
            if !p.is_null() {
                if !(*p).is_null() {
                    text = CStr::from_ptr(*p).to_string_lossy().trim().to_owned()
                }
                SherpaOnnxDestroyOfflineRecognizerResult(p)
            }
            SherpaOnnxDestroyOfflineStream(s);
            text
        }
    }
}
impl Drop for Refiner {
    fn drop(&mut self) {
        unsafe { SherpaOnnxDestroyOfflineRecognizer(self.0) }
    }
}
