/* KV Nord – interface em C da biblioteca kv_nord (Rust).
   Leitura direta de arquivos Nord e motor de piano do ND. */
#pragma once
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* ---- arquivos Nord (.npno, .nsmp4) ---- */
typedef struct KvnFile KvnFile;
typedef struct {
    uint8_t root_key, vel_low, kind, channels;
    uint32_t sample_rate;
    uint64_t frames;
    int64_t loop_start, loop_end;
    float gain_db;
} KvnStrokeInfo;

KvnFile* kvn_open(const char* path_utf8);
void     kvn_close(KvnFile* f);
uint32_t kvn_stroke_count(const KvnFile* f);
int32_t  kvn_stroke_info(const KvnFile* f, uint32_t i, KvnStrokeInfo* out);
int32_t  kvn_root_for_key(const KvnFile* f, uint8_t note);
int64_t  kvn_decode(const KvnFile* f, uint32_t i, float* left, float* right, uint64_t max_frames);

/* ---- motor de piano ---- */
typedef struct KvPiano KvPiano;
enum { KVP_EMPTY = 0, KVP_LOADING = 1, KVP_READY = 2, KVP_ERROR = -1 };

KvPiano* kvp_new(double sample_rate);
void     kvp_free(KvPiano* p);
void     kvp_load(KvPiano* p, const char* path_utf8);   /* .npno ou .sfz; abre em segundo plano */
int32_t  kvp_status(const KvPiano* p);
void     kvp_note_on(KvPiano* p, uint8_t note, uint8_t velocity);
void     kvp_note_off(KvPiano* p, uint8_t note);
void     kvp_controller(KvPiano* p, uint8_t number, uint8_t value);
void     kvp_render_add(KvPiano* p, float* left, float* right, uint32_t frames);

#ifdef __cplusplus
}
#endif
