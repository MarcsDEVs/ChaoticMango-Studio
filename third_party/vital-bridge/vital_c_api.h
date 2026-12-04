/* Copyright (C) 2026 Chaotic Mango contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 * This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
 */

/* Chaotic Mango — Vital headless C ABI (spike).
 * Create/load and parameter calls are control-thread; note/process calls are audio-thread. The wrapper uses Vital's
 * own headless SynthBase/HeadlessSynth; no JUCE UI is instantiated. */
#ifndef MANGO_VITAL_C_API_H
#define MANGO_VITAL_C_API_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct VitalEngine VitalEngine;

VitalEngine *vital_create(double sample_rate);
void vital_destroy(VitalEngine *engine);
void vital_note_on(VitalEngine *engine, int note, float velocity);
void vital_note_off(VitalEngine *engine, int note);
void vital_all_notes_off(VitalEngine *engine);
/* Renders `frames` interleaved-by-channel: left and right are separate planar buffers. */
void vital_process(VitalEngine *engine, float *left, float *right, int frames);

int vital_load_preset(VitalEngine *engine, const char *path);
int vital_save_preset(VitalEngine *engine, const char *path);
/* Full JSON state (Vital's saveToJson/loadFromJson); get copies including the NUL. */
int vital_state_size(VitalEngine *engine);
int vital_get_state(VitalEngine *engine, char *out, int capacity);
int vital_set_state(VitalEngine *engine, const char *json);

int vital_control_count(VitalEngine *engine);
int vital_control_at(VitalEngine *engine, int index, char *name, int capacity, float *value, float *min, float *max);
int vital_control_get(VitalEngine *engine, const char *name, float *value);
int vital_control_set(VitalEngine *engine, const char *name, float value);

#ifdef __cplusplus
}
#endif

#endif
