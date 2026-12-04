/* Copyright (C) 2026 Chaotic Mango contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 * This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
 */

// Direct zyn::Master spike: no FLTK, no DPF, no OSC server. Prints the peak of
// 16 blocks after a note on. See docs/ZYN.md for the build command.

#include "Misc/Config.h"
#include "Misc/Master.h"
#include "Misc/MiddleWare.h"
#include "globals.h"

#include <cmath>
#include <cstdio>
#include <vector>

// The Nio engines reference these globals from the standalone main; this
// spike never starts an audio engine.
zyn::MiddleWare *middleware = nullptr;
char *instance_name = nullptr;

int main()
{
    zyn::SYNTH_T synth;
    synth.samplerate = 48000;
    synth.buffersize = 256;
    synth.oscilsize = 1024;

    zyn::Config config;
    zyn::Master master(synth, &config);
    master.initialize_rt();
    // Part 0 is a piano-ish default patch; channel 0 reaches it.
    master.noteOn(0, 60, 100);

    std::vector<float> l(256), r(256);
    float peak = 0.0f;
    for (int block = 0; block < 16; ++block) {
        master.GetAudioOutSamples(256, 48000, l.data(), r.data());
        for (int i = 0; i < 256; ++i) {
            peak = std::fmax(peak, std::fabs(l[i]));
            peak = std::fmax(peak, std::fabs(r[i]));
        }
    }
    master.noteOff(0, 60);
    std::printf("ZYN_SPIKE peak=%.6f\n", peak);
    return peak > 0.0001f ? 0 : 1;
}
