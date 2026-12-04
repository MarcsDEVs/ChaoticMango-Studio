/* Copyright (C) 2026 Chaotic Mango contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 * This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
 */

// Null test: a direct zyn::Master and the C ABI engine get the same seed, note and blocks; their samples must match
// bit for bit. See docs/ZYN.md for the build command.

#include "zyn_c_api.h"

#include "Misc/Config.h"
#include "Misc/Master.h"
#include "Misc/MiddleWare.h"
#include "globals.h"
#include "rtosc/thread-link.h"

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

// `middleware` and `instance_name` are defined by zyn_c_api.cpp, which this example links.

int main()
{
    constexpr int block = 256;
    constexpr int blocks = 16;

    // Direct Master.
    std::srand(1234);
    zyn::SYNTH_T synth;
    synth.samplerate = 48000;
    synth.buffersize = block;
    synth.oscilsize = 1024;
    synth.alias(false);
    zyn::Config config;
    zyn::Master master(synth, &config);
    rtosc::ThreadLink to_ui(1024, 64), from_ui(1024, 64);
    master.bToU = &to_ui;
    master.uToB = &from_ui;
    master.initialize_rt();

    // C ABI engine with the same seed.
    std::srand(1234);
    ZynEngine *abi = zyn_create(48000, block);
    if (!abi) {
        std::puts("ZYN_NULL create failed");
        return 2;
    }

    master.noteOn(0, 60, 100);
    zyn_note_on(abi, 0, 60, 100);

    std::vector<float> direct_l(block), direct_r(block);
    std::vector<float> abi_l(block), abi_r(block);
    for (int b = 0; b < blocks; ++b) {
        master.GetAudioOutSamples(block, 48000, direct_l.data(), direct_r.data());
        zyn_process(abi, abi_l.data(), abi_r.data(), block);
        for (int i = 0; i < block; ++i) {
            if (std::memcmp(&direct_l[i], &abi_l[i], sizeof(float)) || std::memcmp(&direct_r[i], &abi_r[i], sizeof(float))) {
                std::printf("ZYN_NULL block %d frame %d: direct %.9g/%.9g abi %.9g/%.9g\n", b, i,
                            direct_l[i], direct_r[i], abi_l[i], abi_r[i]);
                zyn_destroy(abi);
                return 1;
            }
        }
    }
    master.noteOff(0, 60);
    zyn_note_off(abi, 0, 60);
    zyn_destroy(abi);
    std::puts("ZYN_NULL bit-exact");
    return 0;
}
