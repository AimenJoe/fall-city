"""Two fixed-length tails. The neck follows the pose, the tip trails the gust."""

from math import sin, cos, pi
from forge import T, V, X, Y, Z


def flutter(B, phase, drape, amplitude):
    for k in (0, 1):
        p = B["Chest"] @ V((-0.122, 0.045 * k, 0.426))
        for n in range(8):
            u = n / 7
            # A crest travels away from the collar. Let the short tail
            # catch up early and twist the hem without stretching it.
            wave = phase - (4.3 - 0.62 * k) * u - 0.83 * k
            pitch = (
                drape
                + 13 * k
                + 12 * u
                + amplitude * (0.26 + 0.87 * u) * sin(wave)
                + 8 * u * sin(2 * wave + 0.64 * k)
            )
            Q = (
                T(p)
                @ Z(178 - 11 * k + 6 * u * cos(wave))
                @ Y(pitch)
                @ X(31 * u * sin(wave + 0.8))
            )
            B[f"Ribbon{k}.{n}"] = Q
            p = Q @ V((0.154 - 0.02 * k, 0, 0))
