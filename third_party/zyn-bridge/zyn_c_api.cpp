/* Copyright (C) 2026 Chaotic Mango contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 * This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
 */

// Chaotic Mango — ZynAddSubFX C ABI (spike).
// Toolkit-free boundary around zyn::Master. See zyn_c_api.h for the thread rules.

#include "zyn_c_api.h"

#include "Misc/Config.h"
#include "Misc/Master.h"
#include "Misc/MiddleWare.h"
#include "globals.h"

#include "rtosc/thread-link.h"

#include <algorithm>
#include <cstdlib>
#include <cstring>
#include <mutex>
#include <new>
#include <sstream>
#include <string>
#include <vector>

#include "rtosc/rtosc.h"

namespace zyn {
// Defined in Misc/Schema.cpp; dumps the port tree's parameter metadata as JSON.
void dump_json(std::ostream &o, const rtosc::Ports &p);
}

// Referenced by the Nio translation units linked into the core; this bridge starts no audio engine.
zyn::MiddleWare *middleware = nullptr;
char *instance_name = nullptr;

struct ZynEngine {
    double rate;
    int max_block;
    zyn::Config config;
    zyn::SYNTH_T synth;
    // Zyn's RT layer writes change notifications to `bToU`; without the middleware we own the two ends.
    rtosc::ThreadLink to_ui{1024, 64};
    rtosc::ThreadLink from_ui{1024, 64};
    // Preallocated so zyn_process never allocates, whatever block size the host asks for.
    std::vector<float> left;
    std::vector<float> right;
    zyn::Master master;

    ZynEngine(double sample_rate, int block)
        : rate(sample_rate), max_block(std::max(block, 1)), config(), synth(make_synth(sample_rate, block)),
          left(std::max(block, 1)), right(std::max(block, 1)), master(synth, &config)
    {
        master.bToU = &to_ui;
        master.uToB = &from_ui;
        master.initialize_rt();
    }

    static zyn::SYNTH_T make_synth(double sample_rate, int block)
    {
        zyn::SYNTH_T s;
        s.samplerate = static_cast<unsigned>(sample_rate > 0.0 ? sample_rate : 44100.0);
        s.buffersize = std::max(block, 1);
        s.oscilsize = 1024;
        // Zero denormal-kill buffer: the random one makes mathematically identical engines differ in the last bits.
        s.alias(false);
        return s;
    }
};

extern "C" {

ZynEngine *zyn_create(double sample_rate, int max_block)
{
    // Zyn allocates its banks and effects here; a control-thread call.
    return new (std::nothrow) ZynEngine(sample_rate, max_block);
}

void zyn_destroy(ZynEngine *engine)
{
    delete engine;
}

void zyn_note_on(ZynEngine *engine, int channel, int note, int velocity)
{
    if (engine)
        engine->master.noteOn(static_cast<char>(channel), static_cast<zyn::note_t>(note), static_cast<char>(velocity));
}

void zyn_note_off(ZynEngine *engine, int channel, int note)
{
    if (engine)
        engine->master.noteOff(static_cast<char>(channel), static_cast<zyn::note_t>(note));
}

void zyn_poly_aftertouch(ZynEngine *engine, int channel, int note, int pressure)
{
    if (engine)
        engine->master.polyphonicAftertouch(static_cast<char>(channel), static_cast<zyn::note_t>(note), static_cast<char>(pressure));
}

void zyn_control_change(ZynEngine *engine, int channel, int control, int value)
{
    if (engine)
        engine->master.setController(static_cast<char>(channel), control, value);
}

void zyn_pitch_bend(ZynEngine *engine, int channel, int value14)
{
    if (engine)
        engine->master.setController(static_cast<char>(channel), zyn::C_pitchwheel, value14 - 8192);
}

void zyn_all_notes_off(ZynEngine *engine)
{
    if (engine)
        engine->master.ShutUp();
}

void zyn_process(ZynEngine *engine, float *left, float *right, int frames)
{
    if (!engine || !left || !right || frames <= 0)
        return;
    int done = 0;
    while (done < frames) {
        const int n = std::min(frames - done, engine->max_block);
        engine->master.GetAudioOutSamples(static_cast<size_t>(n), static_cast<unsigned>(engine->rate),
                                          engine->left.data(), engine->right.data());
        std::memcpy(left + done, engine->left.data(), sizeof(float) * static_cast<size_t>(n));
        std::memcpy(right + done, engine->right.data(), sizeof(float) * static_cast<size_t>(n));
        done += n;
    }
}

int zyn_state_size(ZynEngine *engine)
{
    if (!engine)
        return 0;
    char *data = nullptr;
    const int size = engine->master.getalldata(&data);
    std::free(data);
    return size;
}

int zyn_get_state(ZynEngine *engine, char *out, int capacity)
{
    if (!engine)
        return 0;
    char *data = nullptr;
    const int size = engine->master.getalldata(&data);
    if (data) {
        if (out && capacity >= size)
            std::memcpy(out, data, static_cast<size_t>(size));
        std::free(data);
    }
    return size;
}

int zyn_set_state(ZynEngine *engine, const char *xml)
{
    if (!engine || !xml)
        return 1;
    // The same order Zyn's own plugin uses: defaults, state, regenerate PADsynth, re-init the RT layer.
    engine->master.defaults();
    engine->master.putalldata(xml);
    engine->master.applyparameters();
    engine->master.initialize_rt();
    return 0;
}

static const std::string &parameter_schema()
{
    static std::once_flag once;
    static std::string schema;
    std::call_once(once, [] {
        std::ostringstream out;
        zyn::dump_json(out, zyn::Master::ports);
        schema = out.str();
    });
    return schema;
}

int zyn_schema_size(ZynEngine *engine)
{
    (void)engine;
    return static_cast<int>(parameter_schema().size() + 1);
}

int zyn_get_schema(ZynEngine *engine, char *out, int capacity)
{
    const std::string &schema = parameter_schema();
    const int size = static_cast<int>(schema.size() + 1);
    if (out && capacity >= size)
        std::memcpy(out, schema.c_str(), schema.size() + 1);
    return size;
}

static bool make_param_message(char *path, int len, char *message, size_t capacity, const char *types, float f, int i)
{
    if (!path || len <= 0 || static_cast<size_t>(len) >= 512 || capacity < 512)
        return false;
    char clean[512];
    std::memcpy(clean, path, static_cast<size_t>(len));
    clean[len] = 0;
    if (!std::strcmp(types, "f"))
        rtosc_message(message, capacity, clean, "f", f);
    else
        rtosc_message(message, capacity, clean, "i", i);
    return true;
}

int zyn_param_set_float(ZynEngine *engine, const char *path, int len, float value)
{
    if (!engine)
        return 1;
    char message[512];
    if (!make_param_message(const_cast<char *>(path), len, message, sizeof message, "f", value, 0))
        return 1;
    return engine->master.applyOscEvent(message, false) ? 0 : 1;
}

int zyn_param_set_int(ZynEngine *engine, const char *path, int len, int value)
{
    if (!engine)
        return 1;
    char message[512];
    if (!make_param_message(const_cast<char *>(path), len, message, sizeof message, "i", 0.0f, value))
        return 1;
    return engine->master.applyOscEvent(message, false) ? 0 : 1;
}

int zyn_param_get(ZynEngine *engine, const char *path, int len, float *value)
{
    if (!engine || !path || !value || len <= 0 || static_cast<size_t>(len) >= 512)
        return 1;
    char clean[512];
    std::memcpy(clean, path, static_cast<size_t>(len));
    clean[len] = 0;
    char message[512];
    rtosc_message(message, sizeof message, clean, "");
    while (engine->to_ui.hasNext())
        engine->to_ui.read();
    if (!engine->master.applyOscEvent(message, false))
        return 1;
    while (engine->to_ui.hasNext()) {
        const char *reply = engine->to_ui.read();
        const unsigned args = rtosc_narguments(reply);
        for (unsigned i = 0; i < args; ++i) {
            switch (rtosc_type(reply, i)) {
            case 'f': *value = rtosc_argument(reply, i).f; return 0;
            case 'i': *value = static_cast<float>(rtosc_argument(reply, i).i); return 0;
            case 'c': *value = static_cast<float>(rtosc_argument(reply, i).i); return 0;
            case 'T': *value = rtosc_argument(reply, i).T ? 1.0f : 0.0f; return 0;
            default: break;
            }
        }
    }
    return 1;
}

int zyn_apply_osc(ZynEngine *engine, const char *message)
{
    if (!engine || !message)
        return 1;
    return engine->master.applyOscEvent(message, true) ? 0 : 1;
}

} // extern "C"
