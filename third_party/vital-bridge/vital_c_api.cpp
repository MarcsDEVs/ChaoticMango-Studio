/* Copyright (C) 2026 Chaotic Mango contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 * This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
 */

// Chaotic Mango — Vital headless C ABI (spike). Uses Vital's HeadlessSynth/SoundEngine directly; no JUCE UI.

#include "vital_c_api.h"

#include "JuceHeader.h"
#include "sound_engine.h"
#include "synth_base.h"
#include "synth_parameters.h"

#include <algorithm>
#include <cstring>
#include <new>

class VitalEngine : public HeadlessSynth {
  public:
    explicit VitalEngine(double rate) : time_(0.0) {
        // As HeadlessSynth's own render path does; initEngine() would reset the patch and is not needed for the
        // constructor's default patch.
        getEngine()->setSampleRate(rate);
        getEngine()->setBpm(120.0);
        getEngine()->updateAllModulationSwitches();
    }

    void render(float *left, float *right, int frames) {
        // Vital's headless path processes 64-frame chunks; its internal buffers are sized for that.
        static constexpr int kBlock = 64;
        auto *engine = getEngine();
        int done = 0;
        while (done < frames) {
            const int n = std::min(kBlock, frames - done);
            engine->correctToTime(time_);
            time_ += n / static_cast<double>(engine->getSampleRate());
            engine->process(n);
            const auto *out = reinterpret_cast<const vital::mono_float *>(engine->output(0)->buffer);
            for (int i = 0; i < n; ++i) {
                left[done + i] = out[vital::poly_float::kSize * i];
                right[done + i] = out[vital::poly_float::kSize * i + 1];
            }
            done += n;
        }
    }

    void noteOn(int note, float velocity) { getEngine()->noteOn(note, velocity, 0, 0); }
    void noteOff(int note) { getEngine()->noteOff(note, 0.5f, 0, 0); }
    void allNotesOff() { getEngine()->allSoundsOff(); }

    std::string saveState() { return saveToJson().dump(); }
    bool loadState(const char *data) {
        try {
            return loadFromJson(json::parse(data));
        } catch (...) {
            return false;
        }
    }

  private:
    double time_;
};

extern "C" {

VitalEngine *vital_create(double sample_rate)
{
    return new (std::nothrow) VitalEngine(sample_rate > 0.0 ? sample_rate : 44100.0);
}

void vital_destroy(VitalEngine *engine)
{
    delete engine;
}

void vital_note_on(VitalEngine *engine, int note, float velocity)
{
    if (engine)
        engine->noteOn(note, velocity);
}

void vital_note_off(VitalEngine *engine, int note)
{
    if (engine)
        engine->noteOff(note);
}

void vital_all_notes_off(VitalEngine *engine)
{
    if (engine)
        engine->allNotesOff();
}

void vital_process(VitalEngine *engine, float *left, float *right, int frames)
{
    if (engine && left && right && frames > 0)
        engine->render(left, right, frames);
}

int vital_load_preset(VitalEngine *engine, const char *path)
{
    if (!engine || !path)
        return 1;
    std::string error;
    return engine->loadFromFile(juce::File(path), error) ? 0 : 1;
}

int vital_save_preset(VitalEngine *engine, const char *path)
{
    if (!engine || !path)
        return 1;
    return engine->saveToFile(juce::File(path)) ? 0 : 1;
}

int vital_state_size(VitalEngine *engine)
{
    if (!engine)
        return 0;
    return static_cast<int>(engine->saveState().size() + 1);
}

int vital_get_state(VitalEngine *engine, char *out, int capacity)
{
    if (!engine)
        return 0;
    const std::string state = engine->saveState();
    const int size = static_cast<int>(state.size() + 1);
    if (out && capacity >= size) {
        std::memcpy(out, state.c_str(), state.size() + 1);
    }
    return size;
}

int vital_set_state(VitalEngine *engine, const char *json_state)
{
    if (!engine || !json_state)
        return 1;
    return engine->loadState(json_state) ? 0 : 1;
}

int vital_control_count(VitalEngine *engine)
{
    return engine ? static_cast<int>(engine->getControls().size()) : 0;
}

int vital_control_at(VitalEngine *engine, int index, char *name, int capacity, float *value, float *min, float *max)
{
    if (!engine || index < 0)
        return 1;
    auto &controls = engine->getControls();
    auto it = controls.begin();
    std::advance(it, index);
    if (it == controls.end())
        return 1;
    if (name && capacity > 0) {
        std::strncpy(name, it->first.c_str(), static_cast<size_t>(capacity - 1));
        name[capacity - 1] = 0;
    }
    const auto &details = vital::Parameters::getDetails(it->first);
    if (value)
        *value = it->second->value();
    if (min)
        *min = details.min;
    if (max)
        *max = details.max;
    return 0;
}

int vital_control_get(VitalEngine *engine, const char *name, float *value)
{
    if (!engine || !name || !value)
        return 1;
    auto &controls = engine->getControls();
    auto it = controls.find(name);
    if (it == controls.end())
        return 1;
    *value = it->second->value();
    return 0;
}

int vital_control_set(VitalEngine *engine, const char *name, float value)
{
    if (!engine || !name)
        return 1;
    auto &controls = engine->getControls();
    auto it = controls.find(name);
    if (it == controls.end())
        return 1;
    it->second->set(value);
    return 0;
}

} // extern "C"
