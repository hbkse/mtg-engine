//! Behaviour tests for the red Dark Ascension (DKA) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Murder (from the store) on `target`, paid from the pool, with its dies
/// triggers settled up to a decision.
fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

fn bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    resolve_top(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

/// A turn-1 position with a werewolf (back face up when `back`) and bolts
/// for both players, libraries for both.
fn werewolf_position(card: &OracleId, back: bool) -> GameState {
    let sc = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    if back {
        sc.battlefield_transformed(P0, std::slice::from_ref(card))
            .build()
    } else {
        sc.battlefield(P0, std::slice::from_ref(card)).build()
    }
}

fn bolt_face(s: &GameState, p: PlayerId) -> GameState {
    let other = if p == P0 { P1 } else { P0 };
    bolt(s, p, Target::Player(other))
}

/// Runs to the next turn's upkeep (resolving the werewolf trigger if it
/// triggered), stopping at the draw step. A transform trigger that needs a
/// target (Werewolf Ransacker) is left pending.
fn next_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.number == 2
            && (!s.stack.is_empty() || s.pending.is_some() || s.turn.step == Step::Draw)
    });
    if s.stack.is_empty() || s.pending.is_some() {
        s
    } else {
        resolve_top(&s)
    }
}

/// The old-style werewolf pair: no spells transforms the front; two spells
/// by one player transform the back; one spell each (or none) doesn't.
fn check_werewolf(card: &OracleId, front_p: i32, back_p: i32) {
    let s = werewolf_position(card, false);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p));
    let s = next_upkeep(&s);
    let s = if s.pending.is_some() || !s.stack.is_empty() {
        settle(&s)
    } else {
        s
    };
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "no spells");
    let s = bolt_face(&werewolf_position(card, false), P0);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p), "one spell");
    let s = bolt_face(&bolt_face(&werewolf_position(card, true), P0), P0);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p), "two spells");
    let mut s = bolt_face(&werewolf_position(card, true), P0);
    s.priority = Some(P1);
    let s = bolt_face(&s, P1);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "a spell each");
    let s = next_upkeep(&werewolf_position(card, true));
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "no spells: stays");
}

/// Afflicted Deserter // Werewolf Ransacker: the werewolf pair (3/2, 5/4).
#[test]
fn afflicted_deserter_transforms_with_the_moon() {
    check_werewolf(&AFFLICTED_DESERTER_WEREWOLF_RANSACKER, 3, 5);
}

/// Werewolf Ransacker: when it transforms into it, you may destroy target
/// artifact; if it was put into a graveyard, 3 damage to its controller.
#[test]
fn werewolf_ransacker_destroys_an_artifact_and_burns_its_controller() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[AFFLICTED_DESERTER_WEREWOLF_RANSACKER])
            .battlefield(P1, &[SOL_RING])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build();
    let stake = bf(&s, P1, &SOL_RING);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(stake)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(s.player(P1).life, 17);
    // Declined: nothing is destroyed or damaged.
    let s = build();
    let stake = bf(&s, P1, &SOL_RING);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(stake)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Hinterland Hermit // Hinterland Scourge: the werewolf pair (2/1, 3/2).
#[test]
fn hinterland_hermit_transforms_with_the_moon() {
    check_werewolf(&HINTERLAND_HERMIT_HINTERLAND_SCOURGE, 2, 3);
}

/// Hinterland Scourge must be blocked if able.
#[test]
fn hinterland_scourge_must_be_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[HINTERLAND_HERMIT_HINTERLAND_SCOURGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let w = bf(&s, P0, &HINTERLAND_HERMIT_HINTERLAND_SCOURGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[w], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, w)]).is_ok());
}

/// Alpha Brawl: the target deals damage to each other creature its
/// controller controls, then each of those deals damage back, with no
/// state-based actions between (so creatures dealt lethal damage still
/// deal theirs).
#[test]
fn alpha_brawl_damages_then_gets_damaged_back() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, DOOMED_TRAVELER])
        .battlefield(P0, &[SILVERCLAW_GRIFFIN])
        .hand(P0, &[ALPHA_BRAWL])
        .mana(P0, ManaType::Red, 8)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let griffin = bf(&s, P0, &SILVERCLAW_GRIFFIN);
    // Only an opponent's creature is a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &ALPHA_BRAWL,
            vec![Target::Object(griffin)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &ALPHA_BRAWL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // The Cub and the Traveler took 2 and died; both dealt damage back
    // (2 + 1 = 3 to the 2/2 Bears) before dying.
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &DOOMED_TRAVELER).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &SILVERCLAW_GRIFFIN).is_some());
}

/// Blood Feud: target creature fights another target creature; both may
/// have the same controller.
#[test]
fn blood_feud_makes_two_creatures_fight() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, THRABEN_PUREBLOODS])
        .hand(P0, &[BLOOD_FEUD])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let pure = bf(&s, P1, &THRABEN_PUREBLOODS);
    assert!(
        try_cast(
            &s,
            P0,
            &BLOOD_FEUD,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = settle(&cast(
        &s,
        P0,
        &BLOOD_FEUD,
        vec![Target::Object(bears), Target::Object(pure)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(pure).unwrap().damage, 2);
}

/// Burning Oil: 3 damage to target attacking or blocking creature;
/// flashback {3}{W}.
#[test]
fn burning_oil_hits_creatures_in_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[BURNING_OIL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bears], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &BURNING_OIL,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking or blocking"
    );
    let s = settle(&cast(
        &s,
        P0,
        &BURNING_OIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let card = s.find_in_graveyard(P0, &BURNING_OIL).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![Target::Object(bears)], flashback()).is_err(),
        "the Bears are gone"
    );
}

/// Erdwal Ripper: haste; a +1/+1 counter after combat damage to a player,
/// not in time to add to that damage.
#[test]
fn erdwal_ripper_grows_after_combat_damage() {
    let s = Scenario::new().battlefield(P0, &[ERDWAL_RIPPER]).build();
    let r = bf(&s, P0, &ERDWAL_RIPPER);
    assert!(s.has_keyword(r, Keyword::Haste));
    let s = hit_unblocked(&s, r);
    assert_eq!(s.player(P1).life, 18);
    let s = settle(&s);
    assert_eq!(plus(&s, r), 1);
    assert_eq!(stats(&s, r), (Some(3), Some(2)));
}

/// Faithless Looting: draw two, then discard two; flashback {2}{R}.
#[test]
fn faithless_looting_loots_twice() {
    let s = Scenario::new()
        .hand(P0, &[FAITHLESS_LOOTING])
        .unknown_hand(P0, 1)
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &FAITHLESS_LOOTING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        })
    ));
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 3, "one in hand and two drawn");
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "two discarded and the spell"
    );
    let card = s.find_in_graveyard(P0, &FAITHLESS_LOOTING).unwrap();
    let s = cast_from(&s, P0, card, vec![], flashback()).unwrap();
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 3);
    let s = choose(&s, P0, hand[..2].to_vec());
    assert!(s.find_in_graveyard(P0, &FAITHLESS_LOOTING).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Fires of Undeath: 2 damage to any target; flashback {5}{B}.
#[test]
fn fires_of_undeath_deals_two_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[FIRES_OF_UNDEATH])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FIRES_OF_UNDEATH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    let card = s.find_in_graveyard(P0, &FIRES_OF_UNDEATH).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Player(P1)], flashback()).unwrap());
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P0, &FIRES_OF_UNDEATH).is_none());
}

/// Flayer of the Hatebound: undying; when it returns from the graveyard it
/// (and any creature entering from your graveyard) deals damage equal to its
/// power to any target.
#[test]
fn flayer_of_the_hatebound_hits_for_its_power_when_it_returns() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FLAYER_OF_THE_HATEBOUND])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let f = bf(&s, P0, &FLAYER_OF_THE_HATEBOUND);
    let s = murder(&s, P1, f);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    let f = bf(&s, P0, &FLAYER_OF_THE_HATEBOUND);
    assert_eq!(plus(&s, f), 1);
    assert_eq!(s.player(P1).life, 15, "5 power with the counter");
}

/// Flayer of the Hatebound: another creature entering from your graveyard
/// deals damage equal to its power.
#[test]
fn flayer_of_the_hatebound_triggers_for_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAYER_OF_THE_HATEBOUND])
        .graveyard(P0, &[HIGHBORN_GHOUL])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ZOMBIE_APOCALYPSE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = cast(&s, P0, &ZOMBIE_APOCALYPSE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18, "the 2-power Ghoul");
}

/// Heckling Fiends: {2}{R}: target creature attacks this turn if able.
#[test]
fn heckling_fiends_forces_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[HECKLING_FIENDS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let f = bf(&s, P0, &HECKLING_FIENDS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, f, "attacks this turn if able");
    let s = settle(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
}

/// Hellrider: haste; each creature you control that attacks makes it deal 1
/// damage to the player it's attacking.
#[test]
fn hellrider_pings_for_each_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLRIDER, GRIZZLY_BEARS])
        .build();
    let h = bf(&s, P0, &HELLRIDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[h, bears], P1);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18, "one for each attacker");
    assert!(s.has_keyword(h, Keyword::Haste));
}

/// Increasing Vengeance: copy target instant or sorcery spell you control;
/// twice when cast from a graveyard.
#[test]
fn increasing_vengeance_copies_a_spell_once_or_twice() {
    let build = |from_graveyard: bool| {
        let sc = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 8);
        if from_graveyard {
            sc.graveyard(P0, &[INCREASING_VENGEANCE])
        } else {
            sc.hand(P0, &[INCREASING_VENGEANCE])
        }
        .build()
    };
    for (from_graveyard, damage) in [(false, 6), (true, 9)] {
        let s = build(from_graveyard);
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let bolt_spell = spell_at(&s, 0);
        let s = if from_graveyard {
            let card = s.find_in_graveyard(P0, &INCREASING_VENGEANCE).unwrap();
            cast_from(&s, P0, card, vec![Target::Object(bolt_spell)], flashback()).unwrap()
        } else {
            cast(
                &s,
                P0,
                &INCREASING_VENGEANCE,
                vec![Target::Object(bolt_spell)],
                Payment::from_pool(),
            )
        };
        let mut s = resolve_top(&s);
        // Keep each copy's targets.
        while matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            })
        ) {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        }
        let s = settle(&s);
        assert_eq!(
            s.player(P1).life,
            20 - damage,
            "from graveyard: {from_graveyard}"
        );
    }
}

/// Markov Blademaster: double strike; a counter after each damage step in
/// which it hurts a player.
#[test]
fn markov_blademaster_grows_between_strikes() {
    let s = Scenario::new()
        .battlefield(P0, &[MARKOV_BLADEMASTER])
        .build();
    let m = bf(&s, P0, &MARKOV_BLADEMASTER);
    assert!(s.has_keyword(m, Keyword::DoubleStrike));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[m], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17, "1 first-strike damage, then 2");
    assert_eq!(plus(&s, m), 2);
}

/// Markov Warlord: haste; up to two target creatures can't block this turn.
#[test]
fn markov_warlord_stops_up_to_two_blockers() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, THRABEN_PUREBLOODS])
        .hand(P0, &[MARKOV_WARLORD])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let pure = bf(&s, P1, &THRABEN_PUREBLOODS);
    let s = cast(&s, P0, &MARKOV_WARLORD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(cub)]);
    let s = settle(&s);
    let w = bf(&s, P0, &MARKOV_WARLORD);
    assert!(s.has_keyword(w, Keyword::Haste));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[w], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, w)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(cub, w)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(pure, w)]).is_ok());
}

/// Mondronen Shaman // Tovolar's Magehunter: the werewolf pair (3/2, 5/5).
#[test]
fn mondronen_shaman_transforms_with_the_moon() {
    check_werewolf(&MONDRONEN_SHAMAN_TOVOLARS_MAGEHUNTER, 3, 5);
}

/// Tovolar's Magehunter: whenever an opponent casts a spell, it deals 2
/// damage to that player.
#[test]
fn tovolars_magehunter_punishes_opposing_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[MONDRONEN_SHAMAN_TOVOLARS_MAGEHUNTER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18, "2 from the Magehunter");
    assert_eq!(s.player(P0).life, 17);
}

/// Moonveil Dragon: flying; {R}: each creature you control gets +1/+0 until
/// end of turn.
#[test]
fn moonveil_dragon_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONVEIL_DRAGON, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let d = bf(&s, P0, &MOONVEIL_DRAGON);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(d, Keyword::Flying));
    let i = ability_index(&s, d, "Each creature you control gets +1/+0");
    let s = settle(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, d), (Some(7), Some(5)));
    assert_eq!(stats(&s, mine), (Some(4), Some(2)));
    assert_eq!(stats(&s, theirs), (Some(2), Some(2)));
}

/// Nearheath Stalker, Russet Wolves: statistics and undying.
#[test]
fn nearheath_stalker_returns_with_a_counter() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NEARHEATH_STALKER, RUSSET_WOLVES])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let n = bf(&s, P0, &NEARHEATH_STALKER);
    let w = bf(&s, P0, &RUSSET_WOLVES);
    assert_eq!(stats(&s, n), (Some(4), Some(1)));
    assert_eq!(stats(&s, w), (Some(3), Some(3)));
    let s = murder(&s, P1, n);
    let n = bf(&s, P0, &NEARHEATH_STALKER);
    assert_eq!(stats(&s, n), (Some(5), Some(2)));
}

/// Pyreheart Wolf: whenever it attacks, your creatures gain menace; undying.
#[test]
fn pyreheart_wolf_gives_menace_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PYREHEART_WOLF, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let wolf = bf(&s, P0, &PYREHEART_WOLF);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[wolf, bears], P1);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Menace));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        try_declare_blocks(&s, P1, &[(cub, bears)]).is_err(),
        "menace needs two blockers"
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PYREHEART_WOLF])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let w = bf(&s, P0, &PYREHEART_WOLF);
    let s = murder(&s, P1, w);
    let w = bf(&s, P0, &PYREHEART_WOLF);
    assert_eq!(plus(&s, w), 1);
}

/// Scorch the Fields: destroy target land; 1 damage to each Human creature.
#[test]
fn scorch_the_fields_burns_humans() {
    let s = Scenario::new()
        .battlefield(P0, &[ELGAUD_INQUISITOR])
        .battlefield(P1, &[FOREST, DOOMED_TRAVELER, GRIZZLY_BEARS])
        .hand(P0, &[SCORCH_THE_FIELDS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let ranger = bf(&s, P0, &ELGAUD_INQUISITOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SCORCH_THE_FIELDS,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &DOOMED_TRAVELER).is_none());
    assert_eq!(s.object(ranger).unwrap().damage, 1);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Shattered Perception: discard your hand, then draw that many; flashback.
#[test]
fn shattered_perception_wheels_your_hand() {
    let s = Scenario::new()
        .hand(P0, &[SHATTERED_PERCEPTION])
        .unknown_hand(P0, 3)
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Red, 9)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHATTERED_PERCEPTION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 4, "3 discarded and the spell");
    let card = s.find_in_graveyard(P0, &SHATTERED_PERCEPTION).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &SHATTERED_PERCEPTION).is_none());
}

/// Talons of Falkenrath: flash; enchanted creature has "{1}{R}: +2/+0".
#[test]
fn talons_of_falkenrath_gives_a_pump_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TALONS_OF_FALKENRATH])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &TALONS_OF_FALKENRATH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, bears, "gets +2/+0");
    let s = settle(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, bears), (Some(4), Some(2)));
    let t = bf(&s, P0, &TALONS_OF_FALKENRATH);
    assert!(s.has_keyword(t, Keyword::Flash));
}

/// Wrack with Madness: the creature deals damage to itself equal to its
/// power (deathtouch kills it however big it is).
#[test]
fn wrack_with_madness_damages_a_creature_with_its_own_power() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, THRABEN_PUREBLOODS, KESSIG_RECLUSE])
        .hand(
            P0,
            &[WRACK_WITH_MADNESS, WRACK_WITH_MADNESS, WRACK_WITH_MADNESS],
        )
        .mana(P0, ManaType::Red, 12)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let pure = bf(&s, P1, &THRABEN_PUREBLOODS);
    let recluse = bf(&s, P1, &KESSIG_RECLUSE);
    let wrack = |s: &GameState, t: ObjectId| {
        settle(&cast(
            s,
            P0,
            &WRACK_WITH_MADNESS,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ))
    };
    let s = wrack(&s, bears);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = wrack(&s, pure);
    assert_eq!(s.object(pure).unwrap().damage, 3, "3 power, 5 toughness");
    let s = wrack(&s, recluse);
    assert!(
        s.find_on_battlefield(P1, &KESSIG_RECLUSE).is_none(),
        "deathtouch applies"
    );
}

/// Curse of Bloodletting: damage to the enchanted player is doubled; damage
/// to anyone else isn't, and (rulings) combat damage doubles too.
#[test]
fn curse_of_bloodletting_doubles_damage_to_the_enchanted_player() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_BLOODLETTING, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_BLOODLETTING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let curse = bf(&s, P0, &CURSE_OF_BLOODLETTING);
    assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
    let s = bolt(&s, P0, Target::Player(P1));
    assert_eq!(s.player(P1).life, 14);
    let s = bolt(&s, P0, Target::Player(P0));
    assert_eq!(s.player(P0).life, 17);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 10);
}
