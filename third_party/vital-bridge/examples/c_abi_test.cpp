/* Copyright (C) 2026 Chaotic Mango contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 * This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
 */

// Vital C ABI smoke test: create, play a note and print the peak and control count.

#include "vital_c_api.h"

#include <cmath>
#include <cstdio>
#include <vector>

int main()
{
    VitalEngine *engine = vital_create(48000);
    if (!engine) {
        std::puts("VITAL_ABI create failed");
        return 2;
    }
    std::printf("VITAL_ABI controls=%d\n", vital_control_count(engine));

    std::vector<float> left(256), right(256);
    vital_note_on(engine, 60, 0.8f);
    float peak = 0.0f;
    for (int block = 0; block < 32; ++block) {
        vital_process(engine, left.data(), right.data(), 256);
        for (int i = 0; i < 256; ++i)
            peak = std::fmax(peak, std::fmax(std::fabs(left[i]), std::fabs(right[i])));
    }
    vital_note_off(engine, 60);
    std::printf("VITAL_ABI peak=%.6f\n", peak);
    vital_destroy(engine);
    return peak > 0.0001f ? 0 : 1;
}
