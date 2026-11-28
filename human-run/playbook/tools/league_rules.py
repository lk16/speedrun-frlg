"""Generate the rules of sections league1, postgame, mewtwo, league2 (workstream E, playbook/EXTEND.md). Rewrites
human-run/playbook/sections/{league1,postgame,mewtwo,league2}.json (trainers, shops, branches, notes), keeping every other field."""
import json
import os
import sys

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
SEC = os.path.join(REPO, 'human-run/playbook/sections')

FR, HYPER, MAXP = 'ITEM_FULL_RESTORE', 'ITEM_HYPER_POTION', 'ITEM_MAX_POTION'
AWAKE, ELIXIR, MAXEL, REVIVE = 'ITEM_AWAKENING', 'ITEM_ELIXIR', 'ITEM_MAX_ELIXIR', 'ITEM_REVIVE'
XSPA, XSPE, XACC, GUARD = 'ITEM_X_SPECIAL', 'ITEM_X_SPEED', 'ITEM_X_ACCURACY', 'ITEM_GUARD_SPEC'
FULLHEAL = 'ITEM_FULL_HEAL'
XDEF = 'ITEM_X_DEFEND'


def have(i, n=1):
    return {'have_ge': {'item': i, 'n': n}}


def all_(*c):
    c = [x for x in c if x is not None]
    return c[0] if len(c) == 1 else {'all': list(c)}


def any_(*c):
    return {'any': list(c)}


def not_(c):
    return {'not': c}


def hp_le(f):
    return {'hp_frac_le': f}


def hp_ge(f):
    return {'hp_frac_ge': f}


def status(s):
    return {'status': s}


def stage_le(st, n):
    return {'stage_le': {'stat': st, 'n': n}}


def stage_ge(st, n):
    return {'stage_ge': {'stat': st, 'n': n}}


def pp_le(mv, n):
    return {'pp_le': {'mv': mv, 'n': n}}


def carry(lv=40):
    # Rules for the carry only: a fodder mon dragged in (Whirlwind / Roar) or sent out after a faint
    # does not spend the carry's items.
    return {'level_ge': lv}


def rule(when, then, note=''):
    r = {'then': then}
    if when is not None:
        r = {'when': when, 'then': then}
    if note:
        r['note'] = note
    return r


def item(i):
    return {'item': i}


def move(m):
    return {'move': 'MOVE_' + m}


def heal(th, sleep_fr=True, poison_at=None, para_fr=True, note='', lv=40):
    """In-battle heals of the carry: status first (Awakening, then Full Restore), then HP at or below
    `th` of max: a Hyper Potion (200 HP, a full heal at the carry's 150-190 max HP; prices in
    `decompiled/src/data/items.json`), else a Max Potion, else a Full Restore. A status: a Full Heal while
    the HP is above `th`, else a Full Restore. `lv`: only a mon of at least this level is healed (round 2:
    Mewtwo, not the Blastoise that leads Bruno 2 and is let faint)."""
    c = carry(lv)
    out = [rule(all_(c, status('sleep'), have(AWAKE)), item(AWAKE), 'asleep: Awakening')]
    bad = []
    if sleep_fr:
        bad.append('sleep')
    if para_fr:
        bad.append('paralysis')
    bad.append('freeze')
    for st in bad:
        out.append(rule(all_(c, status(st), not_(hp_le(th)), have(FULLHEAL)), item(FULLHEAL), f'{st}: Full Heal'))
        out.append(rule(all_(c, status(st), have(FR)), item(FR), f'{st}: Full Restore'))
    if poison_at is not None:
        out.append(rule(all_(c, status('poison'), hp_le(poison_at), have(FR)), item(FR), 'poisoned and low'))
    out.append(rule(all_(c, hp_le(th), have(HYPER)), item(HYPER), note or f'HP <= {int(th*100)} %'))
    out.append(rule(all_(c, hp_le(th), have(MAXP)), item(MAXP), note or f'HP <= {int(th*100)} %'))
    out.append(rule(all_(c, hp_le(th), have(FR)), item(FR), note or f'HP <= {int(th*100)} %'))
    return out


def xitem(it, st, upto, keep=0, min_hp=0.5, note=''):
    """Use `it` while the stage `st` is below `upto` and the bag keeps `keep` for later fights."""
    return rule(all_(carry(), stage_le(st, upto - 1), have(it, keep + 1), hp_ge(min_hp)), item(it), note)


def attack(*moves):
    out = []
    for m in moves[:-1]:
        out.append(rule(not_(pp_le('MOVE_' + m, 0)), move(m)))
    out.append(rule(None, move(moves[-1])))
    return out


def refill(mv_low):
    """In battle: an Elixir (10 PP to each move), else a Max Elixir, when the move the fight needs
    is out of PP (`decompiled/src/data/items.h`)."""
    c = all_(carry(), pp_le('MOVE_' + mv_low, 0))
    return [rule(all_(c, have(ELIXIR)), item(ELIXIR), f'{mv_low.title()} out of PP'),
            rule(all_(c, have(MAXEL)), item(MAXEL), f'{mv_low.title()} out of PP')]


def finish(mv, faster=None, min_hp=0.3):
    """The foe is in KO range (its bar at 30-50 %, so its trainer's Full Restore, used below a quarter of
    max HP, does not come first: decompiled/src/battle_ai_switch_items.c ShouldUseItem) and the carry
    moves first: attack instead of healing. `faster`: when the carry is faster (an X Speed stage); None
    when it always is (base speeds, decompiled/src/data/pokemon/species_info.h)."""
    return rule(all_(carry(), {'foe_bar_le': 0.5}, {'foe_bar_gt': 0.3}, hp_ge(min_hp), faster,
                     not_(pp_le('MOVE_' + mv, 0))), move(mv), 'in KO range and faster: finish it')


def mon(species, rules):
    return {'species': 'SPECIES_' + species, 'rules': rules}


def pre(th=0.8, extra=()):
    """Between rooms (field, on the lead): any status -> Full Restore; HP <= th -> Hyper Potion, else
    Full Restore, else Max Potion; then `extra` (PP)."""
    return ([rule(all_(not_(status('none')), not_(hp_le(th)), have(FULLHEAL)), item(FULLHEAL), 'any status: Full Heal'),
             rule(all_(not_(status('none')), have(FR)), item(FR), 'any status: Full Restore')]
            + [rule(hp_le(th), item(HYPER), f'HP <= {int(th*100)} %'),
               rule(hp_le(th), item(MAXP), f'HP <= {int(th*100)} %'),
               rule(hp_le(th), item(FR), f'HP <= {int(th*100)} %')]
            + list(extra))


# ------------------------------------------------------------------------------------- round 1
# The Blastoise carry alone (Main97, main97-route.md section 10). Moves Bite / Surf / Water Pulse /
# Blizzard. X Special budget at the door: 14 (ext-C2-f5, fin-b/fin-c indigo-mart states); Main97 18-20.
# Per-room X Special reserves (bag counts left for later rooms): Lorelei keeps 8, Bruno 6, Agatha 5,
# Lance 3, the Champion 0.
league1 = [
    {
        'trainer': 'TRAINER_ELITE_FOUR_LORELEI', 'level': 52, 'tree': True,
        'pre': pre(0.7),
        'note': 'decompiled/src/data/trainer_parties.h sParty_EliteFourLorelei: Dewgong 52, Cloyster 51, Slowbro 52, '
                'Jynx 54, Lapras 54; every damaging move is Ice or Water (resisted), so the heals wait for 30 % and a '
                'status is left alone (Body Slam paralysis; Lovely Kiss: an Awakening only). X Specials on Dewgong '
                '(Main97: 4), then Bite (Dark, 2x on Slowbro and Jynx), Surf on Jynx and Lapras.',
        'mons': [
            mon('DEWGONG', heal(0.3, sleep_fr=False, para_fr=False) + [xitem(XSPA, 'spa', 3, keep=8)] + attack('BITE', 'SURF')),
            mon('CLOYSTER', heal(0.3, sleep_fr=False, para_fr=False) + attack('BITE', 'SURF')),
            mon('SLOWBRO', heal(0.3, sleep_fr=False, para_fr=False) + attack('BITE', 'SURF')),
            mon('JYNX', heal(0.3, sleep_fr=False, para_fr=False) + attack('SURF', 'BITE')),
            # Water Absorb (decompiled/src/data/pokemon/species_info.h, SPECIES_LAPRAS): no water move.
            # Body Slam is physical: a max non-crit roll is ~48 on a Def-105 carry (guess, gen-3 formula; fin-b-s116), so the
            # 30 % line (44 of 148) left it in one-hit range; 40 % heals above it (ext-L1).
            # Paralysis cured here (Body Slam, 30 %): a paralysed carry lost two of eight turns to Lapras and its
            # Sitrus Berry + Lorelei's Full Restore outlasted it (ext-L1-c-s1163: four Hyper Potions).
            # One X Defend on its first turn (ext-L1): Body Slam (physical) and the confusion self-hits are its damage,
            # and the fight runs 8-12 turns (Sitrus Berry, Lorelei's Full Restores); ext-L1-g lost 2 of 8 here.
            mon('LAPRAS', heal(0.4, sleep_fr=False) + [xitem(XDEF, 'def', 1, keep=4, min_hp=0.5)] + attack('BITE')),
        ],
        'default': heal(0.3, sleep_fr=False, para_fr=False) + attack('BITE', 'SURF'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_BRUNO', 'level': 53, 'tree': True,
        'pre': pre(0.7),
        'note': 'sParty_EliteFourBruno: Onix 51, Hitmonchan 53, Hitmonlee 53, Onix 54, Machamp 56. Main97: 2 X Special + '
                'X Speed on the lead Onix (Earthquake / Rock Tomb), Surf each. Water Pulse on the Onix (4x). Machamp '
                '(Cross Chop, Bulk Up) is slower: in KO range it is attacked, not healed against (a heal-hit loop cost '
                'ext-E-l1a-s84 seven heals). Roar is discouraged below +3 (decompiled/data/battle_ai_scripts.s '
                'AI_CV_Roar), so the setup stops at +2 on the lead Onix (Roar); one more on Hitmonchan\'s first turn '
                '(no Roar after the lead, sParty_EliteFourBruno) makes Surf one-hit the fighters (ext-L1).',
        'mons': [
            # X Defend to +2 first (ext-L1; 550 at the Celadon store 5F, bought after Giovanni 3, victory.json shops):
            # every Bruno hit is physical and a Def-105 carry (fin-b-s116) took 55-82 per hit from the fighters.
            mon('ONIX', [finish('WATER_PULSE')] + heal(0.5)
                + [xitem(XDEF, 'def', 2, keep=2), xitem(XSPA, 'spa', 2, keep=6), xitem(XSPE, 'spe', 1, keep=2)]
                + attack('WATER_PULSE', 'SURF', 'BITE')),
            # A third X Special on Hitmonchan's first turn (no Roar in its moves; the lead Onix has Roar, so +3 waits
            # for it to be gone): at +2 Surf left Hitmonchan / Hitmonlee at 10 % and Machamp at 30 % (ext-L1-b, -c);
            # +3 (x2.5 for x2, decompiled/src/pokemon.c:1442 gStatStageRatios) makes them one-hit. Bruno's order was
            # Onix 51, Hitmonchan, Hitmonlee, Machamp, Onix 54 in all 8 ext-L1-d runs. Was: +4 on the second Onix,
            # which comes last.
            mon('HITMONCHAN', [finish('SURF', stage_ge('spe', 1)),
                               rule(all_(carry(), {'foe_turn_lt': 1}, stage_le('spa', 2), have(XSPA, 6), hp_ge(0.6)),
                                    item(XSPA), 'X Special to +3 (no Roar left)')]
                + heal(0.5) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('HITMONLEE', [finish('SURF', stage_ge('spe', 1))] + heal(0.5) + attack('SURF', 'WATER_PULSE', 'BITE')),
            # Machamp comes last or next to last. A carry of 154 max HP is under the line after every Cross Chop (79-82
            # in ext-L1-c), so once it meets Machamp at a full bar while under 50 % it heals every turn until Cross Chop
            # misses (ext-L1-c-s1165: five Hyper Potions). Hence the 50 % lines on the mons before it (were 40-45 %):
            # the carry meets Machamp above one Cross Chop and Surfs first.
            # The carry is always faster (base 78 vs 55, species_info.h), so a Surf that kills comes first: at +2-4 one
            # Surf takes 60-95 % of Machamp's bar (ext-L1 runs), so at <= 60 % it is attacked down to 20 % HP. The heal
            # line is 50 %: Cross Chop hit 70-80 per turn on every carry in ext-L1-b, and the old 65 % line healed after
            # every hit (4-6 Hyper Potions per Machamp, 162-166 HP carries too).
            mon('MACHAMP', [rule(all_(carry(), {'foe_bar_le': 0.6}, hp_ge(0.2), not_(status('paralysis')),
                                      not_(pp_le('MOVE_SURF', 0))), move('SURF'), 'one Surf kills, and the carry moves first')]
                + heal(0.5) + attack('SURF', 'WATER_PULSE', 'BITE')),
        ],
        'default': heal(0.5) + attack('SURF', 'WATER_PULSE', 'BITE'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_AGATHA', 'level': 54, 'tree': True,
        'pre': pre(0.75),
        'note': 'sParty_EliteFourAgatha: Gengar 54, Golbat 54, Haunter 53, Arbok 56, Gengar 58; Hypnosis, Toxic, '
                'Confuse Ray, Curse, Nightmare, Dream Eater. Every one of them outspeeds the carry: X Speed first, '
                'then one X Special (Main97: X Speed, X Special, 5 Surf). Bite (2x) on the ghosts keeps Surf\'s PP for '
                'Golbat and Arbok. Sleep is cured at once.',
        'mons': [
            # Surf, not Bite: Gengar's Double Team makes a two-hit plan miss (ext-E-l1b-s85: five Bites missed).
            mon('GENGAR', [finish('SURF', stage_ge('spe', 1), min_hp=0.45)] + heal(0.45, poison_at=0.5)
                + [xitem(XSPE, 'spe', 1, keep=1), xitem(XSPA, 'spa', 2, keep=5)] + attack('SURF', 'BITE', 'WATER_PULSE')),
            mon('GOLBAT', [finish('SURF', stage_ge('spe', 1))] + heal(0.45, poison_at=0.5)
                + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('HAUNTER', [finish('BITE', stage_ge('spe', 1))] + heal(0.45, poison_at=0.5)
                + attack('BITE', 'SURF', 'WATER_PULSE')),
            mon('ARBOK', [finish('SURF', stage_ge('spe', 1))] + heal(0.45, poison_at=0.5)
                + attack('SURF', 'WATER_PULSE', 'BITE')),
        ],
        'default': heal(0.45, poison_at=0.5) + attack('SURF', 'WATER_PULSE', 'BITE'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_LANCE', 'level': 55, 'tree': True,
        'pre': pre(0.85, [
            rule(any_(pp_le('MOVE_BLIZZARD', 3), pp_le('MOVE_SURF', 6)), item(ELIXIR), 'Blizzard <= 3 or Surf <= 6 PP'),
            rule(any_(pp_le('MOVE_BLIZZARD', 2), pp_le('MOVE_SURF', 4)), item(MAXEL), 'Blizzard <= 2 or Surf <= 4 PP'),
        ]),
        'note': 'sParty_EliteFourLance: Gyarados 56, Dragonair 54, Dragonair 54 (Thunder Wave), Aerodactyl 58, Dragonite 60; '
                'Hyper Beam on all five (Dragonite\'s does up to ~120 to a Lv 55 carry, guess from the gen-3 formula). '
                'Main97: X Accuracy + X Special on Gyarados, Blizzard on the dragons (4x on Dragonite), Surf on Aerodactyl.',
        'mons': [
            # 50 %, was 55 %: Dragon Rage (a fixed 40) and Bite took a 156-167 HP carry to 87 and back after each heal
            # (2-3 heals on Gyarados in ext-L1-a/b).
            # One X Defend first (ext-L1): the stage stays for Dragonite's and Aerodactyl's Hyper Beams. Heal line 40 %
            # with it (Hyper Beam is physical; Dragon Rage is a fixed 40, so a higher line healed every second turn:
            # 4-5 heals in Lance in ext-L1-h).
            mon('GYARADOS', heal(0.4) + [xitem(XDEF, 'def', 1, keep=0, min_hp=0.5),
                                         xitem(XSPA, 'spa', 2, keep=3, min_hp=0.5), xitem(XACC, 'acc', 1, keep=0, min_hp=0.5)]
                + [rule(not_(pp_le('MOVE_BLIZZARD', 2)), move('BLIZZARD'))] + attack('BITE', 'SURF')),
            mon('DRAGONAIR', heal(0.45) + [rule(not_(pp_le('MOVE_BLIZZARD', 1)), move('BLIZZARD'))]
                + attack('BITE', 'SURF')),
            mon('AERODACTYL', heal(0.6) + attack('SURF', 'WATER_PULSE', 'BITE')),
            # 80 %, was 50 %: Dragonite (base Speed 80 > 78, species_info.h) moves first and its Hyper Beam one-hit a
            # 99/159 carry (ext-L1-e-s1163); one Blizzard (4x) kills it, so the heal comes before the Blizzard.
            mon('DRAGONITE', heal(0.8) + refill('BLIZZARD') + attack('BLIZZARD', 'BITE', 'SURF')),
        ],
        'default': heal(0.6) + attack('BLIZZARD', 'BITE', 'SURF'),
    },
    {
        'trainer': 'TRAINER_CHAMPION_FIRST_BULBASAUR', 'level': 56, 'tree': True,
        'pre': pre(0.9, [
            rule(any_(pp_le('MOVE_BLIZZARD', 2), pp_le('MOVE_SURF', 5)), item(MAXEL), 'Blizzard <= 2 or Surf <= 5 PP'),
            rule(any_(pp_le('MOVE_BLIZZARD', 2), pp_le('MOVE_SURF', 5)), item(ELIXIR), 'Blizzard <= 2 or Surf <= 5 PP'),
        ]),
        'note': 'sParty_ChampionFirstBulbasaur: Pidgeot 59 (Sand Attack, Whirlwind), Alakazam 57, Rhydon 59, Gyarados 59, '
                'Arcanine 61 (Roar), Venusaur 63 (Solar Beam, Sunny Day: a one-hit KO of the carry, guess). Main97: Guard Spec, '
                'X Speed, 3 X Special on Pidgeot, Surf; X Accuracy, Blizzard on Venusaur. Here the setup stops at +2 SpA: '
                'at +3 Whirlwind is encouraged (decompiled/data/battle_ai_scripts.s AI_CV_Roar, stat level > 8) and it '
                'dragged a fodder in (ext-E-l1d-s84), losing the stages. Venusaur charges Solar Beam on its first turn '
                '(no sun), so X Speed gives two Blizzards before it fires; one X Accuracy (Main97: 1) makes Blizzard 70 -> 93 % (ext-L1: the second one was a fifth setup turn under Aerial Ace).',
        'mons': [
            mon('PIDGEOT', heal(0.35)
                + [rule(all_(carry(), {'foe_turn_lt': 1}, have(GUARD)), item(GUARD), 'Guard Spec first (Sand Attack)'),
                   xitem(XSPE, 'spe', 1, keep=0, min_hp=0.35), xitem(XSPA, 'spa', 2, keep=0, min_hp=0.35),
                   xitem(XACC, 'acc', 1, keep=1, min_hp=0.35)]
                + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('VENUSAUR', heal(0.5) + refill('BLIZZARD') + attack('BLIZZARD', 'BITE')),
            mon('ALAKAZAM', heal(0.5) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('RHYDON', heal(0.3) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('GYARADOS', heal(0.45) + attack('BLIZZARD', 'BITE', 'SURF')),
            mon('ARCANINE', heal(0.4) + attack('SURF', 'WATER_PULSE', 'BITE')),
        ],
        'default': heal(0.5) + attack('SURF', 'WATER_PULSE', 'BITE'),
    },
]


# ------------------------------------------------------------------------------------- round 2
# Mewtwo alone (Main97 section 12). Moves Calm Mind / Shock Wave / Earthquake / Psychic (12 PP after
# the PP Up) as the controller teaches them (no Fire Blast, sections/mewtwo.json logistics). Calm Mind is
# +1 SpA +1 SpD (decompiled/src/data/battle_moves.h EFFECT_CALM_MIND); the stages stay for the whole fight.
def cm(upto, min_hp=0.6):
    return rule(all_(carry(60), stage_le('spa', upto - 1), hp_ge(min_hp), not_(pp_le('MOVE_CALM_MIND', 0))),
                move('CALM_MIND'), f'Calm Mind to +{upto}')


def heal2(th, crit=0.25, sleep_fr=True, para_fr=True):
    """Round 2 (Mewtwo, Lv 65+): status cures as `heal`; at or below `th` of max HP, Recover (half of max HP,
    EFFECT_RESTORE_HP, decompiled/src/data/battle_moves.h; 20 PP) instead of a bag heal; the bag only at or
    below `crit` (a foe that hits for more than half through a Recover, or Recover out of PP)."""
    c = carry(65)
    out = [r for r in heal(crit, sleep_fr=sleep_fr, para_fr=para_fr, lv=65)]
    st = [r for r in out if 'status' in json.dumps(r['when'])]
    hp = [r for r in out if r not in st]
    rec = rule(all_(c, hp_le(th), not_(pp_le('MOVE_RECOVER', 0))), move('RECOVER'), f'HP <= {int(th*100)} %: Recover')
    return st + hp + [rec]


def pre2(th=0.75, extra=()):
    # Psychic (12 PP) is the round's scarce move: the Max Elixir as soon as it is nearly out.
    pp = [rule(all_({'level_ge': 65}, pp_le('MOVE_PSYCHIC', 2)), item(MAXEL), 'Psychic <= 2 PP')]
    return ([rule(all_({'hp_le': 0}, have(REVIVE)), item(REVIVE), 'lead fainted: Revive')]
            + pre(th, list(extra) + pp))


def champ_pre(th, extra):
    """The Champion's prep runs on Mewtwo, then on Blastoise (legs3::round2_lead): Mewtwo's heals as pre2;
    Blastoise is revived and healed only below 140 HP (it has to outlast one Megahorn, 136 at most), so the bag's
    heals stay Mewtwo's (ext-E2-h: three Champion fights began with Mewtwo unhealed, the bag empty)."""
    m = [dict(r, when=all_(carry(65), r['when'])) if 'when' in r else dict(r, when=carry(65)) for r in pre2(th, extra)[1:]]
    b = [rule(all_({'level_le': 64}, {'level_ge': 50}, {'hp_le': 140}, have(h)), item(h), 'Blastoise below one Megahorn')
         for h in (MAXP, FR)]
    return [rule(all_({'hp_le': 0}, have(REVIVE)), item(REVIVE), 'lead fainted: Revive')] + b + m


def xsetup2(spa=2, spe=1):
    """X Speed, then X Special to `spa`, on a foe that cannot hurt Mewtwo much (Main97's X items in round 2)."""
    return [xitem(XSPE, 'spe', spe, keep=0, min_hp=0.6), xitem(XSPA, 'spa', spa, keep=0, min_hp=0.6)]


# Round 2, damage-aware (workstream E2, journal 2026-11-29-ext-E2). Numbers from `frlg-human dmg <trainer> 70
# --species SPECIES_MEWTWO --incoming` (the battle engine's damage pipeline, decompiled/src/pokemon.c
# CalculateBaseDamage) over the four Mewtwos the runs caught (HP 229-246, Def 126-145, SpA 212-240, SpD 144-148,
# Spe 191-224): W = the foe's largest non-crit hit on the weakest of them, x1.1 (sandstorm added for Tyranitar);
# kill bar = the bar at or below which the chosen move's min roll on the weakest Mewtwo surely KOs (the bar is
# shown in 10 % steps, rounded: min fraction - 0.07, floored to 0.1). Mewtwo outspeeds every rematch foe but
# Aerodactyl (208; Mewtwo 191-224) unless paralysed (speed / 4, decompiled/src/battle_main.c GetWhoStrikesFirst).
# Recover heals half of max HP (114-123): it is the heal only where W is under 100 (so a Recover nets HP),
# and only above 2W - 115 (else the next hit puts Mewtwo back in range); everywhere else the bag heals
# (items go before moves, decompiled/src/battle_main.c, so a bag heal also beats a faster foe).
HALF = 115


def hp_at(n):
    return {'hp_le': int(n)}


FAST = not_(status('paralysis'))


def foe_stage(st, n):
    return {'foe_stage_ge': {'stat': st, 'n': n}}


def m2(W, kmv, kb, faster=FAST, rec=None, sleep_fr=True, xs=(), boost=None, kills=(), rec_last=True):
    """Mewtwo's rules against one foe: status cures, finish (faster and the foe at or below the kill bar `kb`:
    `kmv`), a Hyper Beam recharge turn (decompiled/data/battle_scripts_1.s BattleScript_EffectRecharge: only after
    a hit), heals at HP <= W, then `xs` (X items), then `kmv`. `boost`: the foe's stat its boosting move raises
    (Dragon Dance: atk, Calm Mind: spa): at its stage k the heal line is W x (2 + k) / 2 (the stage multiplier,
    decompiled/src/pokemon.c gStatStageRatios), a bag heal. `kills`: extra (cond, move) sure KOs tried first."""
    c = carry(65)
    W = int(W)
    rec = W <= 100 if rec is None else rec
    out = [rule(all_(c, status('sleep'), have(AWAKE)), item(AWAKE), 'asleep: Awakening')]
    bad = (['sleep'] if sleep_fr else []) + ['paralysis', 'freeze']
    for st in bad:
        out.append(rule(all_(c, status(st), have(FULLHEAL)), item(FULLHEAL), f'{st}: Full Heal'))
        out.append(rule(all_(c, status(st), have(FR)), item(FR), f'{st}: Full Restore'))
    live = not_(pp_le('MOVE_' + kmv, 0))
    for kc, kmove in kills:
        out.append(rule(all_(c, faster, kc, not_(pp_le('MOVE_' + kmove, 0))), move(kmove), 'a sure KO at this stage and faster'))
    if kb >= 1.0:
        out.append(rule(all_(c, faster, live), move(kmv), 'a sure KO and faster: attack'))
    else:
        out.append(rule(all_(c, faster, {'foe_bar_le': kb}, live), move(kmv), f'its bar <= {int(kb*100)} % and faster: the KO'))
    beam = all_({'foe_used': 'MOVE_HYPER_BEAM'}, not_('foe_missed'))
    rpp = not_(pp_le('MOVE_RECOVER', 0))
    out.append(rule(all_(c, beam, hp_at(W), rpp), move('RECOVER'), 'it must recharge: a free Recover'))
    out.append(rule(all_(c, beam, live), move(kmv), 'it must recharge: attack'))
    if boost:
        for k in (3, 2, 1):
            wk = W * (2 + k) // 2
            # Never at full HP (a Max Potion there does nothing and the turn repeats: ext-E2-c-s1087 spent 55 min
            # on it against a +3 Kingdra).
            out += [rule(all_(c, foe_stage(boost, k), hp_at(wk), not_({'hp_frac_ge': 0.95}), have(h)), item(h),
                         f'its {boost} at +{k}: HP <= {wk}') for h in (MAXP, FR)]
    low = hp_at(W)
    if rec:
        bag = all_(c, any_(hp_at(2 * W - HALF), not_(faster), pp_le('MOVE_RECOVER', 0)), low)
    else:
        bag = all_(c, low)
    out += [rule(all_(bag, have(MAXP)), item(MAXP), f'HP <= {W}: Max Potion'),
            rule(all_(bag, have(FR)), item(FR), f'HP <= {W}: Full Restore')]
    if rec or rec_last:
        out.append(rule(all_(c, low, rpp), move('RECOVER'), f'HP <= {W}: Recover'))
    out += list(xs)
    return out


def blast_switch(to='MEWTWO'):
    """Blastoise (Lv 61, below 65) is on the field against a foe that is Mewtwo's: switch."""
    return rule(all_({'level_le': 64}, {'level_ge': 50}, {'party_alive': 'SPECIES_' + to}),
                {'switch_to': 'SPECIES_' + to}, f'{to.title()} takes this one: switch')


def mew_switch(to='BLASTOISE'):
    return rule(all_(carry(65), {'party_alive': 'SPECIES_' + to}), {'switch_to': 'SPECIES_' + to},
                f'{to.title()} takes this one: switch')


def x2(it, st, upto, cond=None):
    return rule(all_(carry(65), stage_le(st, upto - 1), have(it), cond), item(it), f'{it[5:].replace("_", " ").title()} to +{upto}')


AERO_FAST = all_(FAST, any_({'stat_ge': {'stat': 'spe', 'v': 209}}, stage_ge('spe', 1)))

league2 = [
    {
        'trainer': 'TRAINER_ELITE_FOUR_LORELEI_2', 'tree': True,
        'pre': pre2(0.6),
        'note': 'sParty_EliteFourLorelei2: Dewgong 64, Cloyster 63, Piloswine 63, Jynx 66 (Lovely Kiss), Lapras 66. '
                'Shock Wave on the water types (Cloyster: a sure KO), Psychic on Piloswine, Earthquake on Jynx (Def base '
                '35). Lapras (268 HP, Shock Wave 0.40 at the min roll) took five hits through Lorelei\'s Full Restore and '
                'killed Mewtwo in 2 of 8 (ext-E2-f): one X Special first (0.60, two hits). Their worst hits on Mewtwo are 63-90 (frlg-human dmg --incoming): Recover is the heal.',
        'mons': [
            mon('DEWGONG', m2(77, 'SHOCK_WAVE', 0.4) + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('CLOYSTER', m2(73, 'SHOCK_WAVE', 1.0) + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('PILOSWINE', m2(99, 'PSYCHIC', 0.6) + attack('PSYCHIC', 'EARTHQUAKE')),
            mon('JYNX', m2(90, 'EARTHQUAKE', 0.6) + attack('EARTHQUAKE', 'SHOCK_WAVE', 'PSYCHIC')),
            mon('LAPRAS', m2(100, 'SHOCK_WAVE', 0.3, rec=True, kills=[(all_(stage_ge('spa', 1), {'foe_bar_le': 0.5}), 'SHOCK_WAVE')],
                             xs=[x2(XSPA, 'spa', 1, hp_ge(0.6))]) + attack('SHOCK_WAVE', 'PSYCHIC')),
        ],
        'default': m2(90, 'PSYCHIC', 0.3) + attack('SHOCK_WAVE', 'PSYCHIC'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_BRUNO_2', 'tree': True,
        'pre': pre2(0.6),
        'note': 'sParty_EliteFourBruno2: Steelix 65, Hitmonchan 65, Hitmonlee 65, Steelix 66, Machamp 68. Blastoise '
                'leads (branch bruno-2-blastoise-lead) and takes both Steelix: Surf is a sure KO of the first and '
                '193-228 of the second\'s 195 HP; Steelix hits Blastoise for at most 78 and Mewtwo for 93 while '
                'Mewtwo\'s Earthquake needs three hits. Mewtwo takes the fighters: Psychic is a sure KO of all three '
                '(Machamp 0.95 of its HP at the min roll). Each side switches to the other (the switch-in takes one '
                'hit). Without Blastoise, Earthquake on Steelix with Recover (its worst hit 93 < half of max HP).',
        'mons': [
            mon('STEELIX', [rule(all_(carry(65), hp_le(0.5), {'party_alive': 'SPECIES_BLASTOISE'}, have(h)), item(h),
                                 'heal before leaving: the switch back in takes a hit') for h in (MAXP, FR)]
                + [rule(all_(carry(65), hp_ge(0.5), {'party_alive': 'SPECIES_BLASTOISE'}), {'switch_to': 'SPECIES_BLASTOISE'},
                        'Blastoise takes Steelix: switch')] + m2(102, 'EARTHQUAKE', 0.2) + attack('SURF', 'EARTHQUAKE', 'PSYCHIC')),
            mon('HITMONCHAN', [blast_switch()] + m2(61, 'PSYCHIC', 1.0) + attack('PSYCHIC', 'SURF', 'EARTHQUAKE')),
            mon('HITMONLEE', [blast_switch()] + m2(108, 'PSYCHIC', 1.0) + attack('PSYCHIC', 'SURF', 'EARTHQUAKE')),
            mon('MACHAMP', [blast_switch()] + m2(86, 'PSYCHIC', 0.8) + attack('PSYCHIC', 'SURF', 'EARTHQUAKE')),
        ],
        'default': m2(100, 'PSYCHIC', 0.5) + attack('PSYCHIC', 'SURF', 'EARTHQUAKE'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_AGATHA_2', 'tree': True,
        'pre': pre2(0.6),
        'note': 'sParty_EliteFourAgatha2: Gengar 66, Crobat 66, Misdreavus 65, Arbok 68, Gengar 70. Psychic is a sure KO '
                'of all but Misdreavus (0.69 at the min roll: two hits) and Mewtwo is faster than all of them (Gengar 70: '
                '180), so Mewtwo attacks unless paralysed or asleep. Shadow Ball hits Mewtwo for up to 114: no Recover '
                'here (it would not net HP), the bag at HP <= W. Gengar and Misdreavus have Levitate (no Earthquake). Arbok takes Earthquake (0.88 of its HP at the min roll) to keep Psychic\'s 12 PP for Lance (ext-E2-d-s87 met Kingdra with none).',
        'mons': [
            mon('GENGAR', m2(126, 'PSYCHIC', 1.0) + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('CROBAT', m2(106, 'PSYCHIC', 1.0) + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('MISDREAVUS', m2(115, 'PSYCHIC', 0.6) + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('ARBOK', m2(91, 'EARTHQUAKE', 0.8) + attack('EARTHQUAKE', 'PSYCHIC', 'SHOCK_WAVE')),
        ],
        'default': m2(126, 'PSYCHIC', 1.0) + attack('PSYCHIC', 'SHOCK_WAVE'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_LANCE_2', 'tree': True,
        'pre': pre2(0.7, [
            rule(all_(carry(65), any_(pp_le('MOVE_PSYCHIC', 6), pp_le('MOVE_SHOCK_WAVE', 4))), item(MAXEL), 'Psychic <= 6 or Shock Wave <= 4 PP'),
            rule(all_(carry(65), any_(pp_le('MOVE_PSYCHIC', 6), pp_le('MOVE_SHOCK_WAVE', 4))), item(ELIXIR), 'Psychic <= 6 or Shock Wave <= 4 PP'),
        ]),
        'note': 'sParty_EliteFourLance2: Gyarados 68 (Thunder Wave, Dragon Dance), Dragonite 66, Kingdra 66, Aerodactyl 70 '
                '(speed 208), Dragonite 72; Hyper Beam on all five (up to 145 on Mewtwo). Shock Wave on Gyarados (0.88 '
                'at the min roll), Psychic on the dragons (Dragonite 72: three hits at +0), Shock Wave or Psychic on '
                'Aerodactyl. W is the largest hit other than Hyper Beam (its recharge turn is a free Recover; a heal line '
                'at Hyper Beam\'s 145 spent the bag in ext-E2-a/c). Paralysis is cured at once (Mewtwo at a quarter speed lost to Dragonite in ext-E-l2k-s1087). '
                'A Hyper Beam recharge turn is free: X Special then (two Psychics instead of three on the dragons).',
        'mons': [
            mon('GYARADOS', m2(93, 'SHOCK_WAVE', 0.8, boost='atk',
                               faster=all_(FAST, any_(not_(foe_stage('spe', 1)), {'stat_ge': {'stat': 'spe', 'v': 205}})))
                + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('DRAGONITE', m2(92, 'PSYCHIC', 0.3,
                                xs=[x2(XSPA, 'spa', 1, any_(all_({'foe_used': 'MOVE_HYPER_BEAM'}, not_('foe_missed')), hp_ge(0.9)))])
                + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('KINGDRA', m2(86, 'PSYCHIC', 0.4, boost='atk', faster=all_(FAST, not_(foe_stage('spe', 2))), xs=[x2(XSPA, 'spa', 1, hp_ge(0.9))]) + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('AERODACTYL', m2(85, 'SHOCK_WAVE', 0.4, faster=AERO_FAST) + attack('SHOCK_WAVE', 'PSYCHIC')),
        ],
        'default': m2(92, 'PSYCHIC', 0.3) + attack('PSYCHIC', 'SHOCK_WAVE'),
    },
    {
        'trainer': 'TRAINER_CHAMPION_REMATCH_BULBASAUR', 'tree': True,
        'pre': champ_pre(0.9, [
            rule(all_(carry(65), any_(pp_le('MOVE_PSYCHIC', 3), pp_le('MOVE_SHOCK_WAVE', 3), pp_le('MOVE_EARTHQUAKE', 5))), item(MAXEL),
                 'Psychic or Shock Wave <= 3, Earthquake <= 5 PP'),
            rule(all_(carry(65), any_(pp_le('MOVE_PSYCHIC', 3), pp_le('MOVE_SHOCK_WAVE', 3), pp_le('MOVE_EARTHQUAKE', 5))), item(ELIXIR),
                 'Psychic or Shock Wave <= 3, Earthquake <= 5 PP'),
        ]),
        'note': 'sParty_ChampionRematchBulbasaur: Heracross 72 (Megahorn: up to 330 on Mewtwo, a one-hit KO; Psychic '
                'is 0.90-1.13 of its HP, so one Psychic in four or five fails to KO), Alakazam 73 (181), Tyranitar 72 '
                '(Crunch up to 138 plus sandstorm), Gyarados 73, Arcanine 73 (Overheat 145), Venusaur 75. Blastoise '
                'leads (branch champion-2-blastoise-lead, revived and healed by the room prep): it outlasts one '
                'Megahorn (136 at most) and Surfs, and Mewtwo comes in free when it faints and finishes Heracross '
                '(Blastoise is never switched out: a switch gave a free Sludge Bomb on Mewtwo in ext-E2-d). '
                'Earthquake on Alakazam (Def base 45), Tyranitar and Arcanine; one X Special before Shock Wave on Gyarados '
                '(0.70 of its HP at the min roll, 1.05 at +1: a hit that leaves it under a quarter brings the Champion\'s Full '
                'Restore, decompiled/src/battle_ai_switch_items.c ShouldUseItem, and Gyarados Dragon Danced through four '
                'of them in ext-E2-e-s87) and Psychic on Venusaur (0.80, 1.20 at +1). Recover nets nothing against Tyranitar: without the X Attacks Mewtwo attacks rather than loop on '
                'Recover (20 Recovers in ext-E2-d-s2083).',
        'mons': [
            mon('HERACROSS', m2(0, 'PSYCHIC', 1.0, rec=False) + attack('SURF', 'PSYCHIC')),
            # Main97's sweep (main97-route.md section 12: X Attack x2-3 on Alakazam, then one Earthquake each on
            # Alakazam, Tyranitar, Arcanine). Earthquake at +2 is 1.00 of Alakazam's HP at the min roll, at +3
            # 1.05 of Tyranitar's and 1.37 of Arcanine's; Alakazam's own hits are 60-74 (Calm Mind raises them).
            mon('ALAKAZAM',
                m2(82, 'EARTHQUAKE', 0.4, boost='spa', kills=[(stage_ge('atk', 3), 'EARTHQUAKE')],
                     xs=[x2('ITEM_X_ATTACK', 'atk', 3, all_({'hp_ge': 90}, *[any_(not_(foe_stage('spa', k)), {'hp_ge': 82 * (2 + k) // 2 + 1}) for k in (1, 2, 3)]))])
                + attack('EARTHQUAKE', 'SHOCK_WAVE')),
            mon('TYRANITAR', m2(166, 'EARTHQUAKE', 0.3, rec_last=False, kills=[(stage_ge('atk', 3), 'EARTHQUAKE'),
                                                              (all_(stage_ge('atk', 2), {'foe_bar_le': 0.7}), 'EARTHQUAKE')])
                + attack('SURF', 'EARTHQUAKE', 'SHOCK_WAVE')),
            mon('GYARADOS', m2(106, 'SHOCK_WAVE', 0.6, boost='atk', rec=True, kills=[(stage_ge('spa', 1), 'SHOCK_WAVE')],
                               xs=[x2(XSPA, 'spa', 1, hp_ge(0.5))]) + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('ARCANINE', m2(160, 'EARTHQUAKE', 0.4, kills=[(stage_ge('atk', 2), 'EARTHQUAKE')])
                + attack('SURF', 'EARTHQUAKE', 'PSYCHIC')),
            mon('VENUSAUR', m2(145, 'PSYCHIC', 0.7, kills=[(stage_ge('spa', 1), 'PSYCHIC')], xs=[x2(XSPA, 'spa', 1, hp_ge(0.6))]) + attack('PSYCHIC', 'SHOCK_WAVE')),
        ],
        'default': m2(150, 'PSYCHIC', 0.5) + attack('PSYCHIC', 'SHOCK_WAVE'),
    },
]


# ------------------------------------------------------------------------------------- postgame
# The Blastoise carry (Lv 57-61) after the first Hall of Fame. Only the Rocket Warehouse admins are the
# playbook's (ext-A-post-s89 died 20 times to the first admin's Vileplume, which resists Surf); the grunts,
# ruin maniacs and Gideon stay with the controller (controller_fallback).
postgame = [
    {
        'trainer': 'TRAINER_TEAM_ROCKET_ADMIN', 'level': 59, 'tree': True,
        'pre': pre(0.8, [rule(pp_le('MOVE_BLIZZARD', 1), item(ELIXIR), 'Blizzard <= 1 PP (Vileplume, Golbat)')]),
        'note': 'decompiled/src/data/trainer_parties.h sParty_TeamRocketAdmin: Muk 52 (Minimize), Arbok 53, Vileplume 54 '
                '(Sleep Powder, Stun Spore, Giga Drain; grass/poison resists Surf); one Hyper Potion '
                '(decompiled/src/data/trainers.h). Blizzard on Vileplume (2x).',
        'mons': [
            mon('MUK', heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('ARBOK', heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('VILEPLUME', heal(0.55) + attack('BLIZZARD', 'SURF', 'BITE')),
        ],
        'default': heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE'),
    },
    {
        'trainer': 'TRAINER_TEAM_ROCKET_ADMIN_2', 'level': 59, 'tree': True,
        'pre': pre(0.9, [rule(pp_le('MOVE_BLIZZARD', 0), item(ELIXIR), 'Blizzard out of PP (Golbat)')]),
        'note': 'sParty_TeamRocketAdmin2: Golbat 53, Weezing 54 (Explosion), Houndoom 55 (Crunch, Flamethrower); one '
                'Hyper Potion. Both warehouse deaths in ext-E-pgd were here: Blastoise came in unhealed (no room prep: '
                '51/181 HP in s89) and Weezing\'s Explosion took the last 105 HP (s87). Now the prep heals above 90 %; '
                'Explosion does up to 167 to a Lv 58-59 Blastoise (frlg-human dmg TRAINER_TEAM_ROCKET_ADMIN_2 59 '
                '--incoming: 334 with a crit), so against Weezing Blastoise heals at HP <= 170 and finishes it with Surf '
                'at its bar <= 50 % (Surf 97-115 of its 147 HP; Blastoise 123-126 Spe, Weezing 73). Blizzard is a sure '
                'KO of Golbat (70 % accuracy), Surf of Houndoom. The Explosion heal is for its first turn only: a heal line of '
                '170 under Thunderbolt (70) healed every turn and emptied the bag (ext-E2-wb-s87-s1087).',
        'mons': [
            mon('GOLBAT', heal(0.45) + [rule(not_(pp_le('MOVE_BLIZZARD', 0)), move('BLIZZARD'))]
                + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('WEEZING', [rule(all_(carry(), {'foe_bar_le': 0.5}, not_(status('paralysis')), not_(pp_le('MOVE_SURF', 0))),
                                 move('SURF'), 'its bar <= 50 % and faster: Surf is a sure KO')]
                + heal(0.3) + [rule(all_(carry(), {'hp_le': 170}, any_({'foe_turn_lt': 1}, status('paralysis')), have(h)), item(h),
                                    'HP <= 170 on its first turn (or slower): Explosion range') for h in (HYPER, MAXP, FR)]
                + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('HOUNDOOM', [rule(all_(carry(), {'hp_ge': 40}, not_(pp_le('MOVE_SURF', 0))), move('SURF'),
                                  'Surf is a sure KO')]
                + heal(0.3) + attack('SURF', 'WATER_PULSE', 'BITE')),
        ],
        'default': heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE'),
    },
]
postgame_branches = [
    {'name': 'five-island-center',
     'when': 'always',
     'note': 'Heal at the Five Island Center before the warehouse, always: PP too (Blizzard is the Vileplume plan). '
             'Guess: about 20 s; the old route had no heal there and lost to the first admin (ext-A-post-s89); a '
             'conditional heal (HP < 90 %) let s89 in at full HP but with the Meadow grunts still ahead.'},
]


E_NOTES = {
    'league1': [
        'Workstream E (2026-11-28, journal 2026-11-28-23-00-ext-E-league.md): the five fights are the playbook\'s '
        '(controller_fallback no longer applies to them); the between-room heals and Elixirs are each trainer\'s `pre` '
        '(legs2::room_prep replaces the controller\'s league_prep); the Indigo shopping list is `shops` below.',
        'Carry level: Blastoise Lv 51-52 at the Indigo mart in the phase-0 states (ext-A-smoke2-s83..90, ext-A-ext-s91..94), '
        'Main97 Lv 50: not underleveled. The bag is what is short: X Special 11-12 (Main97 18-20), X Accuracy 0-2 (Main97 '
        '2-3), 12-14 heals. Requested from the purchases before Indigo (workstream C, celadon-shopping / Saffron): X Special '
        'to 20, X Accuracy to 3, X Speed to 4 (350 / 950 / 350 each at Celadon 5F, decompiled/data/maps/'
        'CeladonCity_DepartmentStore_5F/scripts.inc), and Hyper Potions with the spare money (1200 at Saffron / '
        'Cinnabar, decompiled/src/data/items.json; a full heal of a carry under 200 HP).',
    ],
    'league2': [
        'Workstream E (2026-11-28): Mewtwo leads every rematch room (legs3 round2_planned skips the controller\'s '
        'Blastoise-first lead choice and PP swaps). Moves as taught by the controller: Calm Mind, Shock Wave, '
        'Earthquake, Psychic (12 PP).',
    ],
    'postgame': [
        'Workstream E (2026-11-28): only the warehouse admins are the playbook\'s; branch five-island-center heals '
        'before the warehouse (legs3 warehouse). Everything else stays with the controller (controller_fallback).',
    ],
    'mewtwo': [
        'Workstream E: param mewtwo_keep_recover = 1 (legs3 mewtwo): Mewtwo keeps Recover and skips the Calm Mind TM; '
        'with mewtwo_skip_calm_mind = 1 the Calm Mind TM is not taught: its moves are Recover, Shock Wave, Earthquake, '
        'Psychic. Recover is round 2\'s heal (league2.json heal2). Tried and dropped: Calm Mind instead of Earthquake '
        '(ext-E-l2j: Steelix\'s physical hits beat it at Bruno 2, Psychic and Shock Wave ran dry at Lance 2).',
        'Workstream E (2026-11-28): the Mewtwo encounter (Master Ball) is left to workstream D\'s encounter rules '
        '(mewtwo.enc.json); without one the controller throws the Master Ball (controller_fallback). The rematch '
        'shopping at league2-entry is `shops` below.',
    ],
}


def write(sec_id, trainers, notes=None, extra=None):
    p = os.path.join(SEC, sec_id + '.json')
    d = json.load(open(p))
    d['trainers'] = trainers
    if notes is not None:
        d['notes'] = notes
    for k, v in (extra or {}).items():
        d[k] = v
    for n in E_NOTES.get(sec_id, []):
        if n not in d['notes']:
            d['notes'].append(n)
    with open(p, 'w') as f:
        json.dump(d, f, indent=1, ensure_ascii=False)
        f.write('\n')


if __name__ == '__main__':
    write('league1', league1, extra={'shops': [{
        'at': 'indigo-mart', 'mart': 'MAP_INDIGO_PLATEAU_POKEMON_CENTER_1F',
        'buy': [[FR, 1], [MAXP, 14]],
        'note': 'Round 1 heals (applied by legs2::league_shop at the indigo-mart stage, after the controller sells the '
                'valuables and the unused TMs): one Full Restore for a status on a low carry (the bag also has 3-5 Full '
                'Heals and 1-2 Awakenings for sleep at Agatha, Thunder Wave at Lance), then Max Potions (2500, every HP heal '
                'of a carry under 200 HP) to 14, as far as the money goes. ext-L1: was Full Restores to 5 (15000 of ¥17 k, '
                'the rest unspent); the Hyper Potions bought at Saffron after Giovanni 3 (victory.json shops, 1200) are '
                'most of the heals. Main97: Full Restore x5 '
                'used in round 1, about 9 at the door (main97-route.md section 10).'}]})
    write('league2', league2, extra={'branches': [{
        'name': 'bruno-2-blastoise-lead', 'when': 'always',
        'note': 'Blastoise (Lv 61, Surf 2x on both Steelix) leads Bruno 2; Mewtwo takes the fighters (the rules switch). '
                'The room prep heals Mewtwo first, then Blastoise (legs3::round2_lead).'}, {
        'name': 'champion-2-blastoise-lead', 'when': 'always',
        'note': 'Blastoise leads the Champion (revived and healed by the room prep) and takes the first Megahorn, so Mewtwo '
                'comes in free on a hurt Heracross. Mewtwo leads Lorelei 2, Agatha 2 and Lance 2.'}]})
    write('mewtwo', [], extra={'params': {'mewtwo_keep_recover': 1, 'mewtwo_skip_calm_mind': 1},'shops': [{
        'at': 'mewtwo', 'mart': 'MAP_CELADON_CITY_DEPARTMENT_STORE_5F',
        'buy': [['ITEM_X_ATTACK', 4], [XSPA, 5]],
        'note': 'After Mewtwo (legs3 mewtwo): fly from Cerulean to Celadon, store 5F (X Attack 500, X Special 350, '
                'decompiled/src/data/items.json; CeladonCity_DepartmentStore_5F/scripts.inc). Indigo sells no X items. '
                'X Attack x3 on the Champion\'s Alakazam make Earthquake a sure KO of Alakazam, Tyranitar and Arcanine '
                '(Main97: X Attack 3 -> 1 / 3 -> 0 in round 2); without them Tyranitar (Crunch 138 per hit, two '
                'Earthquakes leave it under a quarter and the Champion\'s four Full Restores bring it back) beat all six '
                'Champion fights of ext-E2-a.'}, {
        'at': 'league2-entry', 'mart': 'MAP_INDIGO_PLATEAU_POKEMON_CENTER_1F',
        'sell': ['ITEM_TM38', 'ITEM_TM04'],
        'buy': [[REVIVE, 2], [FULLHEAL, 4], [FR, 1], [MAXP, 12]],
        'note': 'Round 2 heals (legs2::league_shop at league2-entry, after the controller\'s sales): TM38 (this Mewtwo learns Shock Wave, not Fire Blast) are sold; '
                'then two Revives (a fainted Mewtwo is revived between rooms), two Full Heals (Hypnosis, Thunder Wave), '
                'two Full Restores, and Max Potions (2500: a full heal of Mewtwo\'s ~250 HP for less than a Full Restore) '
                'to 12, as far as the money goes. Indigo sells no Hyper Potion or Max Revive '
                '(decompiled/data/maps/IndigoPlateau_PokemonCenter_1F/scripts.inc:53-61). '
                'Main97: Full Restore 5 -> 2 and one Max Elixir in round 2 (main97-route.md section 12).'}]})
    write('postgame', postgame, extra={'branches': postgame_branches, 'shops': [{
        'at': 'icefall', 'mart': 'MAP_FOUR_ISLAND_MART',
        'sell': ['ITEM_TM38', 'ITEM_TM04'],
        'buy': [['ITEM_ESCAPE_ROPE', 5], [MAXP, 4], ['ITEM_FULL_HEAL', 1]],
        'note': 'Four Island Mart (decompiled/data/maps/FourIsland_Mart/scripts.inc: Ultra Ball, Full Restore, Max Potion, '
                'Revive, Ice Heal, Full Heal, Escape Rope, Max Repel). TM38 and TM04 are sold (this Mewtwo learns Shock Wave and keeps Recover, no Calm Mind; '
                'selling the Great Balls soft-locked shop::sell in the Poke Balls pocket, ext-E-l2f). Then 5 Escape Ropes (legs3::ROPES = 4: Icefall pocket, Back room, Dotted Hole, Cerulean Cave, plus a spare; ext-M: 3 ran out after Mewtwo in 4 of 6 runs; '
                'was: 3), Max Potions to 4, then a Full Heal (Stun Spore, Sleep Powder): '
                'ext-E2-wa-s89 had ¥5.5 k, spent it on ropes and Full Heals and met admin 2 at 22 HP with no heal. ext-E-pga/pgb/pgc: 2 of 4 '
                'seeds lost to the admins, each with no heal or cure left (no money after the post-HoF Great Balls).'}]})
    print('written')
