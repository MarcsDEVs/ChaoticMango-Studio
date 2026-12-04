/* Copyright (C) 2026 Chaotic Mango contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 * This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
 */

// Chaotic Mango — ZynAddSubFX C ABI (spike).
// This is the toolkit-free boundary the Rust/nih-plug wrapper calls. Create, load
// state and edit parameters on a control thread; call note/process on the audio
// thread only. No allocation happens in zyn_process.

#ifndef MANGO_ZYN_C_API_H
#define MANGO_ZYN_C_API_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct ZynEngine ZynEngine;

/* Control thread. `max_block` is the largest block zyn_process will be given. */
ZynEngine *zyn_create(double sample_rate, int max_block);
void zyn_destroy(ZynEngine *engine);

/* Audio thread. */
void zyn_note_on(ZynEngine *engine, int channel, int note, int velocity);
void zyn_note_off(ZynEngine *engine, int channel, int note);
void zyn_poly_aftertouch(ZynEngine *engine, int channel, int note, int pressure);
void zyn_control_change(ZynEngine *engine, int channel, int control, int value);
void zyn_pitch_bend(ZynEngine *engine, int channel, int value14);
void zyn_all_notes_off(ZynEngine *engine);
void zyn_process(ZynEngine *engine, float *left, float *right, int frames);

/* Control thread. Returns the XML state size including its NUL, or 0. */
int zyn_state_size(ZynEngine *engine);
int zyn_get_state(ZynEngine *engine, char *out, int capacity);
/* Returns 0 on success. Applies defaults first, as Zyn's own host does. */
int zyn_set_state(ZynEngine *engine, const char *xml);

/* The rtosc parameter schema as JSON (`zyn::dump_json`); cached per process. */
int zyn_schema_size(ZynEngine *engine);
int zyn_get_schema(ZynEngine *engine, char *out, int capacity);

/* One parameter by its schema path (not NUL terminated; `len` bytes). Set returns 0 on success; get fills
 * `*value` and returns 0. Types follow the schema: `int` for 'i'/'c'/'t', float for 'f'. */
int zyn_param_set_float(ZynEngine *engine, const char *path, int len, float value);
int zyn_param_set_int(ZynEngine *engine, const char *path, int len, int value);
int zyn_param_get(ZynEngine *engine, const char *path, int len, float *value);

/* Full parameter tree: apply one OSC message such as "/part0/Pvolume f 0.5". Returns 0 when Zyn accepted it. */
int zyn_apply_osc(ZynEngine *engine, const char *message);

#ifdef __cplusplus
}
#endif

#endif
