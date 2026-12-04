/* Copyright (C) 2026 Chaotic Mango contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 * This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
 */

// C ABI smoke test: render a note, capture the XML state, restore it, and render
// again. See docs/ZYN.md for the build command.

#include "zyn_c_api.h"

#include <cmath>
#include <cstdio>
#include <cstring>
#include <vector>

static float render_peak(ZynEngine *e)
{
    std::vector<float> l(256), r(256);
    float peak = 0.0f;
    for (int b = 0; b < 16; ++b) {
        zyn_process(e, l.data(), r.data(), 256);
        for (int i = 0; i < 256; ++i)
            peak = std::fmax(peak, std::fmax(std::fabs(l[i]), std::fabs(r[i])));
    }
    return peak;
}

int main()
{
    ZynEngine *e = zyn_create(48000, 256);
    if (!e) {
        std::puts("ZYN_ABI create=failed");
        return 2;
    }
    const int size = zyn_state_size(e);
    std::vector<char> state(static_cast<size_t>(size > 0 ? size : 1));
    const int got = zyn_get_state(e, state.data(), size);
    std::printf("ZYN_ABI state_size=%d got=%d prefix=%.16s\n", size, got, state.data());

    zyn_note_on(e, 0, 60, 100);
    const float first = render_peak(e);
    zyn_note_off(e, 0, 60);

    const int applied = zyn_set_state(e, state.data());
    zyn_note_on(e, 0, 64, 100);
    const float second = render_peak(e);
    zyn_note_off(e, 0, 64);

    std::printf("ZYN_ABI first_peak=%.6f set_state=%d second_peak=%.6f\n", first, applied, second);
    zyn_destroy(e);
    return (first > 0.0001f && second > 0.0001f && applied == 0) ? 0 : 1;
}
