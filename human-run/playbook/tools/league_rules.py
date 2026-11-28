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
# Blizzard. X Special budget at the door: 11-12 (ext-A-smoke2 indigo-mart states); Main97 18-20.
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
            mon('LAPRAS', heal(0.3, sleep_fr=False, para_fr=False) + attack('BITE')),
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
                'AI_CV_Roar), so the setup stops at +2.',
        'mons': [
            mon('ONIX', [finish('WATER_PULSE')] + heal(0.4) + [xitem(XSPA, 'spa', 2, keep=6), xitem(XSPE, 'spe', 1, keep=2)]
                + attack('WATER_PULSE', 'SURF', 'BITE')),
            mon('HITMONCHAN', [finish('SURF', stage_ge('spe', 1))] + heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('HITMONLEE', [finish('SURF', stage_ge('spe', 1))] + heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('MACHAMP', [finish('SURF')] + heal(0.65) + attack('SURF', 'WATER_PULSE', 'BITE')),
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
            mon('GYARADOS', heal(0.55) + [xitem(XSPA, 'spa', 2, keep=3, min_hp=0.55), xitem(XACC, 'acc', 1, keep=0, min_hp=0.55)]
                + [rule(not_(pp_le('MOVE_BLIZZARD', 2)), move('BLIZZARD'))] + attack('BITE', 'SURF')),
            mon('DRAGONAIR', heal(0.45) + [rule(not_(pp_le('MOVE_BLIZZARD', 1)), move('BLIZZARD'))]
                + attack('BITE', 'SURF')),
            mon('AERODACTYL', heal(0.6) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('DRAGONITE', heal(0.5) + refill('BLIZZARD') + attack('BLIZZARD', 'BITE', 'SURF')),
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
                '(no sun), so X Speed gives two Blizzards before it fires; two X Accuracies make Blizzard (70) sure.',
        'mons': [
            mon('PIDGEOT', heal(0.35)
                + [rule(all_(carry(), {'foe_turn_lt': 1}, have(GUARD)), item(GUARD), 'Guard Spec first (Sand Attack)'),
                   xitem(XSPE, 'spe', 1, keep=0, min_hp=0.35), xitem(XSPA, 'spa', 2, keep=0, min_hp=0.35),
                   xitem(XACC, 'acc', 2, keep=0, min_hp=0.35)]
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
    return ([rule(all_({'hp_le': 0}, have(REVIVE)), item(REVIVE), 'lead fainted: Revive')]
            + pre(th, extra))


def xsetup2(spa=2, spe=1):
    """X Speed, then X Special to `spa`, on a foe that cannot hurt Mewtwo much (Main97's X items in round 2)."""
    return [xitem(XSPE, 'spe', spe, keep=0, min_hp=0.6), xitem(XSPA, 'spa', spa, keep=0, min_hp=0.6)]


league2 = [
    {
        'trainer': 'TRAINER_ELITE_FOUR_LORELEI_2', 'tree': True,
        'pre': pre2(0.5),
        'note': 'sParty_EliteFourLorelei2: Dewgong 64, Cloyster 63, Piloswine 63, Jynx 66 (Lovely Kiss), Lapras 66. Calm '
                'Mind twice on Dewgong, then Shock Wave on the water types, Psychic on Piloswine. A Lovely Kiss sleep is waited out (Jynx hits for little; two Full Restores went on it in ext-E-l2c-s1083).',
        'mons': [
            mon('DEWGONG', heal2(0.45, sleep_fr=False) + [cm(2)] + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('CLOYSTER', heal2(0.45, sleep_fr=False) + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('PILOSWINE', heal2(0.45, sleep_fr=False) + attack('PSYCHIC', 'SHOCK_WAVE')),
            # Lovely Kiss: cured here (Jynx slept Mewtwo through 20 turns in ext-E-l2i/l2j); Earthquake is a sure 2HKO
            # on its Def (base 35, species_info.h).
            mon('JYNX', heal2(0.45) + attack('EARTHQUAKE', 'SHOCK_WAVE', 'PSYCHIC')),
            mon('LAPRAS', heal2(0.45, sleep_fr=False) + attack('SHOCK_WAVE', 'PSYCHIC')),
        ],
        'default': heal2(0.45, sleep_fr=False) + attack('SHOCK_WAVE', 'PSYCHIC'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_BRUNO_2', 'tree': True,
        'pre': pre2(0.5),
        'note': 'sParty_EliteFourBruno2: Steelix 65 (Crunch, Earthquake), Hitmonchan 65, Hitmonlee 65 (Mega Kick), '
                'Steelix 66, Machamp 68. Earthquake on both Steelix (2x; Steelix is Ground, immune to Shock Wave: ext-E-l2a lost three seeds to that), Psychic on the fighters '
                '(Main97: Fire Blast on Steelix; this Mewtwo has no Fire Blast). Blastoise leads (branch bruno-2-blastoise-lead): '
                'Surf is 2x on Steelix and it spends its own HP, no item (the heals are Mewtwo\'s, lv 65); when it faints '
                'Mewtwo comes in. Bruno 2 cost Mewtwo three Full Restores in ext-E-l2b/l2d.',
        'mons': [
            mon('STEELIX', heal2(0.45) + attack('SURF', 'EARTHQUAKE', 'PSYCHIC')),
            mon('HITMONCHAN', heal2(0.45) + attack('PSYCHIC', 'SURF', 'SHOCK_WAVE')),
            mon('HITMONLEE', heal2(0.45) + attack('PSYCHIC', 'SURF', 'SHOCK_WAVE')),
            mon('MACHAMP', heal2(0.45) + attack('PSYCHIC', 'SURF', 'SHOCK_WAVE')),
        ],
        'default': heal2(0.45) + attack('PSYCHIC', 'SURF', 'SHOCK_WAVE'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_AGATHA_2', 'tree': True,
        'pre': pre2(0.5),
        'note': 'sParty_EliteFourAgatha2: Gengar 66, Crobat 66, Misdreavus 65, Arbok 68, Gengar 70; Shadow Ball (2x on '
                'Mewtwo), Hypnosis, Confuse Ray. Psychic on all (2x on the poison types); Gengar has Levitate '
                '(no Earthquake). Main97: one X Special on Misdreavus, then one hit each.',
        'mons': [
            mon('GENGAR', heal2(0.5) + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('CROBAT', heal2(0.5) + attack('PSYCHIC', 'SHOCK_WAVE')),
            # Psychic's 12 PP are the round's budget (ext-E-l2f-s1087 reached Lance 2 without them): Shock Wave on
            # Misdreavus, Earthquake (2x) on Arbok.
            mon('MISDREAVUS', heal2(0.5) + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('ARBOK', heal2(0.5) + attack('EARTHQUAKE', 'PSYCHIC', 'SHOCK_WAVE')),
        ],
        'default': heal2(0.5) + attack('PSYCHIC', 'SHOCK_WAVE'),
    },
    {
        'trainer': 'TRAINER_ELITE_FOUR_LANCE_2', 'tree': True,
        'pre': pre2(0.5, [
            rule(any_(pp_le('MOVE_PSYCHIC', 5), pp_le('MOVE_SHOCK_WAVE', 5)), item(MAXEL), 'Psychic or Shock Wave <= 5 PP'),
            rule(any_(pp_le('MOVE_PSYCHIC', 5), pp_le('MOVE_SHOCK_WAVE', 5)), item(ELIXIR), 'Psychic or Shock Wave <= 5 PP'),
        ]),
        'note': 'sParty_EliteFourLance2: Gyarados 68 (Dragon Dance, Thunder Wave), Dragonite 66, Kingdra 66, Aerodactyl 70, '
                'Dragonite 72; Hyper Beam on all five. Shock Wave on Gyarados at once (4x; it falls below a quarter, so Lance spends his Full Restore instead of attacking: decompiled/src/battle_ai_switch_items.c ShouldUseItem; two Calm Minds first cost two Hyper Beams in ext-E-l2b), Shock '
                'Wave on Aerodactyl (2x), Psychic on the dragons.',
        'mons': [
            mon('GYARADOS', heal2(0.55) + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('DRAGONITE', heal2(0.58) + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('KINGDRA', heal2(0.5) + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('AERODACTYL', heal2(0.55) + attack('SHOCK_WAVE', 'PSYCHIC')),
        ],
        'default': heal2(0.55) + attack('PSYCHIC', 'SHOCK_WAVE'),
    },
    {
        'trainer': 'TRAINER_CHAMPION_REMATCH_BULBASAUR', 'tree': True,
        'pre': pre2(0.6, [
            rule(any_(pp_le('MOVE_PSYCHIC', 3), pp_le('MOVE_SHOCK_WAVE', 3)), item(MAXEL), 'Psychic or Shock Wave <= 3 PP'),
            rule(any_(pp_le('MOVE_PSYCHIC', 3), pp_le('MOVE_SHOCK_WAVE', 3)), item(ELIXIR), 'Psychic or Shock Wave <= 3 PP'),
        ]),
        'note': 'sParty_ChampionRematchBulbasaur: Heracross 72 (Megahorn: a one-hit KO of Mewtwo, guess), Alakazam 73, '
                'Tyranitar 72, Gyarados 73, Arcanine 73 (Overheat), Venusaur 75. Psychic Heracross at once (Mewtwo is faster); '
                'Earthquake on Alakazam (Def base 45; two Calm Minds and Shock Waves met its own Calm Minds and cost two Full Restores in ext-E-l2g-s87); Earthquake Tyranitar; Shock Wave Gyarados (4x).',
        'mons': [
            mon('HERACROSS', heal2(0.3) + attack('PSYCHIC', 'SHOCK_WAVE')),
            mon('ALAKAZAM', heal2(0.5) + xsetup2() + attack('EARTHQUAKE', 'SHOCK_WAVE')),
            mon('TYRANITAR', heal2(0.55) + attack('EARTHQUAKE', 'SHOCK_WAVE')),
            mon('GYARADOS', heal2(0.5) + attack('SHOCK_WAVE', 'PSYCHIC')),
            mon('ARCANINE', heal2(0.55) + attack('EARTHQUAKE', 'PSYCHIC', 'SHOCK_WAVE')),
            mon('VENUSAUR', heal2(0.5) + attack('PSYCHIC', 'SHOCK_WAVE')),
        ],
        'default': heal2(0.5) + attack('PSYCHIC', 'SHOCK_WAVE'),
    },
]


# ------------------------------------------------------------------------------------- postgame
# The Blastoise carry (Lv 57-61) after the first Hall of Fame. Only the Rocket Warehouse admins are the
# playbook's (ext-A-post-s89 died 20 times to the first admin's Vileplume, which resists Surf); the grunts,
# ruin maniacs and Gideon stay with the controller (controller_fallback).
postgame = [
    {
        'trainer': 'TRAINER_TEAM_ROCKET_ADMIN', 'level': 59, 'tree': True,
        'pre': pre(0.8),
        'note': 'decompiled/src/data/trainer_parties.h sParty_TeamRocketAdmin: Muk 52 (Minimize), Arbok 53, Vileplume 54 '
                '(Sleep Powder, Stun Spore, Giga Drain; grass/poison resists Surf); one Hyper Potion '
                '(decompiled/src/data/trainers.h). Blizzard on Vileplume (2x).',
        'mons': [
            mon('MUK', heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('ARBOK', heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('VILEPLUME', heal(0.45) + attack('BLIZZARD', 'SURF', 'BITE')),
        ],
        'default': heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE'),
    },
    {
        'trainer': 'TRAINER_TEAM_ROCKET_ADMIN_2', 'level': 59, 'tree': True,
        'note': 'sParty_TeamRocketAdmin2: Golbat 53, Weezing 54 (Explosion), Houndoom 55 (Crunch, Flamethrower); one '
                'Hyper Potion. Blizzard on Golbat (2x) while it has PP, Surf on the rest (2x on Houndoom).',
        'mons': [
            mon('GOLBAT', heal(0.45) + [rule(not_(pp_le('MOVE_BLIZZARD', 1)), move('BLIZZARD'))]
                + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('WEEZING', heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE')),
            mon('HOUNDOOM', heal(0.45) + attack('SURF', 'WATER_PULSE', 'BITE')),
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
        'buy': [[FR, 5], [MAXP, 14]],
        'note': 'Round 1 heals (applied by legs2::league_shop at the indigo-mart stage, after the controller sells the '
                'valuables and the unused TMs): Full Restores to 5 for the status cures (sleep at Agatha, Thunder Wave '
                'at Lance), then Max Potions (2500, every HP heal of a carry under 200 HP) to 14, as far as the money '
                'goes. The Hyper Potions bought before (1200 at Celadon / Saffron) come on top. Main97: Full Restore x5 '
                'used in round 1, about 9 at the door (main97-route.md section 10).'}]})
    write('league2', league2, extra={'branches': [{
        'name': 'bruno-2-blastoise-lead', 'when': 'always',
        'note': 'Blastoise (Lv 61, Surf 2x on both Steelix) leads Bruno 2 and is not healed; Mewtwo (legs3::round2_lead) '
                'leads every other rematch room, revived by the room rules if it fainted.'}]})
    write('mewtwo', [], extra={'params': {'mewtwo_keep_recover': 1, 'mewtwo_skip_calm_mind': 1},'shops': [{
        'at': 'league2-entry', 'mart': 'MAP_INDIGO_PLATEAU_POKEMON_CENTER_1F',
        'sell': ['ITEM_TM38', 'ITEM_TM04'],
        'buy': [[REVIVE, 2], [FULLHEAL, 2], [FR, 2], [MAXP, 12]],
        'note': 'Round 2 heals (legs2::league_shop at league2-entry, after the controller\'s sales): TM38 (this Mewtwo learns Shock Wave, not Fire Blast) are sold; '
                'then two Revives (a fainted Mewtwo is revived between rooms), two Full Heals (Hypnosis, Thunder Wave), '
                'two Full Restores, and Max Potions (2500: a full heal of Mewtwo\'s ~250 HP for less than a Full Restore) '
                'to 12, as far as the money goes. Indigo sells no Hyper Potion or Max Revive '
                '(decompiled/data/maps/IndigoPlateau_PokemonCenter_1F/scripts.inc:53-61). '
                'Main97: Full Restore 5 -> 2 and one Max Elixir in round 2 (main97-route.md section 12).'}]})
    write('postgame', postgame, extra={'branches': postgame_branches, 'shops': [{
        'at': 'icefall', 'mart': 'MAP_FOUR_ISLAND_MART',
        'sell': ['ITEM_TM38'],
        'buy': [['ITEM_ESCAPE_ROPE', 4], ['ITEM_FULL_HEAL', 2], [MAXP, 4]],
        'note': 'Four Island Mart (decompiled/data/maps/FourIsland_Mart/scripts.inc: Ultra Ball, Full Restore, Max Potion, '
                'Revive, Ice Heal, Full Heal, Escape Rope, Max Repel). TM38 is sold (this Mewtwo learns Shock Wave; '
                'selling the Great Balls soft-locked shop::sell in the Poke Balls pocket, ext-E-l2f). Then the controller\'s 4 Escape Ropes, 2 Full Heals (the admin\'s '
                'Vileplume has Sleep Powder and Stun Spore) and 4 Max Potions for the warehouse. ext-E-pga/pgb/pgc: 2 of 4 '
                'seeds lost to the admins, each with no heal or cure left (no money after the post-HoF Great Balls).'}]})
    print('written')
