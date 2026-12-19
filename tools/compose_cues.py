"""Bake Lantern Vale's original cues as signed mono PCM (standard library only)."""
import math
from pathlib import Path
import random
import struct
import wave

RATE = 44100
TAU = 2 * math.pi
OUT = Path(__file__).resolve().parents[1] / "assets" / "cues"

def strike(t, noise):
    # Close cloth sweep followed by a brief, audible steel/wood contact.
    return 0.65 * math.sin(1200*t - 510*t*t) * math.exp(-t*34) + 0.44 * noise * math.exp(-t*24)

def ward(t, noise):
    return sum(amp * math.sin(TAU * hz * t) * math.exp(-t * damp)
               for hz, amp, damp in [(741, .47, 11), (1134, .31, 19), (2045, .18, 26), (2845, .11, 31)]) + noise*.10*math.exp(-t*80)

def resolve(t, noise):
    # Large frame drum, breath and a subdued iron tail.
    return math.sin(TAU * (66*t + 2.2*(1-math.exp(-t*28)))) * math.exp(-t*11) + .31*noise*math.exp(-t*18)

def block(t, noise):
    return (.73*math.sin(TAU*226*t) + .31*math.sin(TAU*318*t)) * math.exp(-t*21) + .56*noise*math.exp(-t*46)

def gust(t, noise):
    return .53*noise*math.sin(math.pi*min(1., t/.21)) + .6*math.sin(TAU*(216*t-210*t*t))*math.exp(-t*9)

def pluck(t, hz):
    if t < 0:
        return 0.
    tail = math.exp(-t*7)
    return min(1., t*430) * tail * sum(a*math.sin(TAU*hz*k*t) for k, a in [(1,.66), (2,.25), (3,.075), (5,.035)])

def opened(t, noise):
    return pluck(t, 220) + .46*pluck(t-.086, 329.63) + .26*pluck(t-.19, 440) + .46*resolve(t, noise)

def earned(t, _):
    return .78*pluck(t, 293.66) + .68*pluck(t-.17, 440) + .57*pluck(t-.35, 587.33)

def warning(t, noise):
    attack = min(1., t*35) * math.exp(-t*4)
    return attack * (.64*math.sin(TAU * (155*t + 32*t*t))
                     + .22*math.sin(TAU * (302*t + 48*t*t))
                     + .15*noise)

def coinscale(t, noise):
    # A folded receipt and a single brass pan ring, not a coin payout.
    frac = max(0., t - .11)
    paper = .42 * noise * (math.exp(-t*22) + .68*math.exp(-abs(t-.08)*39))
    ring = (.56*math.sin(TAU*613*frac) + .23*math.sin(TAU*1770*frac)) * math.exp(-frac*12)
    return paper + min(1., frac*340) * ring

def step(t, noise):
    return .71 * noise * math.exp(-t*33) + .36*math.sin(TAU*115*t)*math.exp(-t*45)

def vault_cross(t, noise):
    # Two struck bronze branches with a slower, lower response behind them.
    def bell(d, hz):
        if d <= 0.:
            return 0.
        modes = ((1., .52, 6.), (1.51, .18, 9.), (2.36, .22, 14.), (3.91, .09, 26.))
        return min(1., d*240) * sum(a*math.sin(TAU*hz*k*d)*math.exp(-b*d) for k,a,b in modes)
    return bell(t, 246.94) + .67*bell(t-.13, 185.) + noise*.13*math.exp(-t*33)

def vault_sweep(t, noise):
    # A scraping draw, with a short close metallic tail. No bass-only cue.
    e = math.sin(math.pi*min(t/.60, 1.))
    return e*(.50*noise + .39*math.sin(TAU*(360*t - 170*t*t)) +
              .13*math.sin(TAU*(790*t - 325*t*t)))

def spoils(t, noise):
    # Cloth wraps around the pickup, then a small pitched clasp click.
    fabric = .36*noise*math.exp(-t*24.)
    return fabric + .61*pluck(t-.018, 392.) + .33*pluck(t-.069, 523.25)

def fox_guard(t, noise):
    # Paw scrape, leather tension and the short harness ring at contact.
    return .36*noise*math.exp(-t*24) + .31*math.sin(TAU*279*t)*math.exp(-t*24) + .34*pluck(t-.023, 621.5)

def fox_mend(t, noise):
    return .14*noise*math.exp(-t*38) + .64*pluck(t, 349.23) + .48*pluck(t-.086, 523.25)

def fox_ward(t, noise):
    return .12*noise*math.exp(-t*21) + .61*pluck(t, 233.08) + .42*pluck(t-.068, 349.62) + .35*pluck(t-.146, 466.16)

def write(name, duration, gain, fn):
    rng = random.Random(name)
    samples = []
    smoothed = 0.
    for i in range(round(RATE * duration)):
        t = i / RATE
        raw = rng.uniform(-1., 1.)
        smoothed += (raw - smoothed) * .28
        fading = min(1., t/.004, max(0., duration-t)/.028)
        samples.append(max(-1., min(1., fn(t, .72*smoothed + .28*raw) * fading * gain)))
    pcm = struct.pack("<"+"h"*len(samples), *(round(s*32767) for s in samples))
    with wave.open(str(OUT / (name + ".wav")), "wb") as w:
        w.setparams((1, 2, RATE, len(samples), "NONE", "Uncompressed"))
        w.writeframes(pcm)

if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    for args in [
        ("strike", .20, .56, strike), ("parry", .47, .62, ward),
        ("impact", .52, .66, resolve), ("block", .21, .54, block),
        ("art", .27, .47, gust), ("gate", .76, .52, opened),
        ("clear", 1.27, .64, earned), ("warning", .76, .48, warning),
        ("step", .15, .46, step), ("exchange", .56, .53, coinscale),
        ("vault_cross", .66, .67, vault_cross), ("vault_sweep", .61, .58, vault_sweep),
        ("spoils", .35, .49, spoils),
        ("fox_guard", .22, .43, fox_guard), ("fox_mend", .37, .41, fox_mend),
        ("fox_ward", .46, .44, fox_ward),
    ]:
        write(*args)
