//! Behaviour tests for the red Modern Horizons 2 (MH2) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Four card types: instant, sorcery, creature, land.
const FOUR_TYPES: [OracleId; 4] = [SHOCK, DIVINATION, GRIZZLY_BEARS, FOREST];
/// Three of them, over four cards.
const THREE_TYPES: [OracleId; 4] = [SHOCK, DIVINATION, GRIZZLY_BEARS, HILL_GIANT];

/// Main phase, P0's, with mana to spare; both players have libraries.
fn main_phase() -> Scenario {
    plenty(Scenario::new(), P0)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// P0 casts the card from hand, paying from the pool; it's on the stack.
fn put(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn alive(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

fn in_graveyard(s: &GameState, player: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(player, card).is_some()
}

/// `player`'s tokens with this name ("Goblin" is "Goblin Token", 111.4).
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

/// P0 discards the card for a free artifact's ability, which resolves.
fn discard(sc: Scenario, card: &OracleId) -> GameState {
    let s = sc.permanent(P0, discarder()).build();
    let c = s.find_in_hand(P0, card).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(c)],
        ..Payment::default()
    };
    // The madness trigger, above the ability the discard paid for.
    resolve_top(&activate(&s, P0, d, 0, vec![], payment).unwrap())
}

/// The card madness, cascade or suspend offers to cast now.
fn offered(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("nothing offered: {other:?}"),
    }
}

fn cast_madness(s: &GameState) -> GameState {
    let payment = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    cast_from(s, P0, offered(s), vec![], payment).unwrap()
}

/// P0 suspends the card from hand from the pool.
fn suspend(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::suspend(P0, id)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Passes `n` of P0's upkeeps, each removing a time counter, up to the offer
/// to cast the card if that was the last.
fn time_passes(s: &GameState, n: u32) -> GameState {
    let mut s = s.clone();
    for _ in 0..n {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.number > turn && s.turn.active_player == P0 && !s.stack.is_empty()
        });
        s = resolve_stack(&s);
    }
    s
}

/// Arcbound Slasher: modular 4, and riot's choice of an additional +1/+1
/// counter or haste; its counters move when it dies.
#[test]
fn arcbound_slasher_riots_with_a_counter_or_haste() {
    let s = main_phase()
        .hand(P0, &[ARCBOUND_SLASHER, DOOM_BLADE])
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&put(&s, &ARCBOUND_SLASHER, vec![]));
    let id = enter_choice_for(&s, &ARCBOUND_SLASHER);
    let haste = option(&s, P0, 0);
    assert_eq!(pt(&haste, id), (4, 4));
    assert!(haste.has_keyword(id, Keyword::Haste));
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, id), (5, 5));
    assert!(!s.has_keyword(id, Keyword::Haste));
    // Modular: all its +1/+1 counters, riot's too, on an artifact creature.
    let s = resolve_top(&put(&s, &DOOM_BLADE, vec![obj(id)]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let no = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(bears)],
        },
        &ApplyFlags::NONE,
    );
    assert!(no.is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(thopter)]));
    assert_eq!(plus_counters(&option(&s, P0, 0), thopter), 0);
    assert_eq!(plus_counters(&option(&s, P0, 1), thopter), 5);
}

/// Arcbound Tracker: menace, modular 2, a counter for each spell but the
/// first, even if it was that first spell itself.
#[test]
fn arcbound_tracker_grows_from_the_second_spell_on() {
    let s = main_phase()
        .hand(P0, &[ARCBOUND_TRACKER, SHOCK, SHOCK])
        .build();
    let s = resolve_top(&put(&s, &ARCBOUND_TRACKER, vec![]));
    let id = bf(&s, P0, &ARCBOUND_TRACKER);
    assert_eq!(pt(&s, id), (2, 2));
    assert!(s.has_keyword(id, Keyword::Menace));
    let s = resolve_stack(&put(&s, &SHOCK, vec![Target::Player(P1)]));
    assert_eq!(plus_counters(&s, id), 3, "the turn's second spell");
    let s = resolve_stack(&put(&s, &SHOCK, vec![Target::Player(P1)]));
    assert_eq!(plus_counters(&s, id), 4, "and the third");

    // On the battlefield already: the first spell does nothing.
    let s = main_phase()
        .battlefield(P0, &[ARCBOUND_TRACKER])
        .counters(P0, &ARCBOUND_TRACKER, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[SHOCK])
        .build();
    let id = bf(&s, P0, &ARCBOUND_TRACKER);
    let s = put(&s, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(plus_counters(&resolve_stack(&s), id), 2);
}

#[test]
fn arcbound_whelp_flies_breathes_fire_and_is_modular() {
    let s = main_phase()
        .hand(P0, &[ARCBOUND_WHELP, DOOM_BLADE])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let s = resolve_top(&put(&s, &ARCBOUND_WHELP, vec![]));
    let id = bf(&s, P0, &ARCBOUND_WHELP);
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = resolve_top(&use_ability(&s, P0, &ARCBOUND_WHELP, "{R}", vec![]).unwrap());
    let s = resolve_top(&use_ability(&s, P0, &ARCBOUND_WHELP, "{R}", vec![]).unwrap());
    assert_eq!(pt(&s, id), (4, 2));
    // Any artifact creature, an opponent's too.
    let s = resolve_top(&put(&s, &DOOM_BLADE, vec![obj(id)]));
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(thopter)]));
    assert_eq!(plus_counters(&option(&s, P0, 1), thopter), 2);
}

#[test]
fn battle_plan_pumps_at_combat_and_landcycles_for_a_basic() {
    let s = main_phase()
        .battlefield(P0, &[BATTLE_PLAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(giant)],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(pt(&s, bears), (4, 2));

    // Not on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BATTLE_PLAN, GRIZZLY_BEARS])
        .build();
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.active_player, P1);

    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BATTLE_PLAN])
        .library(P0, &[SHOCK, EVOLVING_WILDS, MOUNTAIN, FOREST])
        .build();
    let s = resolve_top(&cycle(&s, P0, &BATTLE_PLAN));
    let wilds = find_in_library(&s, P0, &EVOLVING_WILDS).unwrap();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let nonbasic = GameAction::ChooseObjects {
        player: P0,
        objects: vec![wilds],
    };
    assert!(apply(&s, nonbasic, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

#[test]
fn blazing_rootwalla_pumps_once_a_turn_and_comes_in_free_when_discarded() {
    let s = main_phase().battlefield(P0, &[BLAZING_ROOTWALLA]).build();
    let id = bf(&s, P0, &BLAZING_ROOTWALLA);
    let s = resolve_top(&use_ability(&s, P0, &BLAZING_ROOTWALLA, "+2/+0", vec![]).unwrap());
    assert_eq!(pt(&s, id), (3, 1));
    assert!(use_ability(&s, P0, &BLAZING_ROOTWALLA, "+2/+0", vec![]).is_err());

    // Madness {0}: no mana needed. Declined, it goes to the graveyard.
    let s = discard(
        Scenario::new().hand(P0, &[BLAZING_ROOTWALLA]),
        &BLAZING_ROOTWALLA,
    );
    assert_eq!(s.player(P0).life, 20, "the madness trigger resolves first");
    let declined = option(&s, P0, 0);
    assert!(in_graveyard(&declined, P0, &BLAZING_ROOTWALLA));
    let s = resolve_stack(&cast_madness(&s));
    assert!(s.find_on_battlefield(P0, &BLAZING_ROOTWALLA).is_some());
}

/// Bloodbraid Marauder: it has cascade only with delirium, judged as it
/// becomes cast (ruling): what's sacrificed for its mana counts, and an
/// emptied graveyard doesn't undo it.
#[test]
fn bloodbraid_marauder_cascades_only_with_delirium() {
    let cast_it = |graveyard: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[BLOODBRAID_MARAUDER])
            .battlefield(P0, &[TORMODS_CRYPT])
            .graveyard(P0, graveyard)
            .library(P0, &[FOREST, GRIZZLY_BEARS, SHOCK, DIVINATION])
            .build();
        put(&s, &BLOODBRAID_MARAUDER, vec![])
    };
    let s = cast_it(&THREE_TYPES);
    assert_eq!(s.stack.len(), 1, "no delirium, no cascade");
    let s = resolve_top(&s);
    let id = bf(&s, P0, &BLOODBRAID_MARAUDER);
    assert_eq!(pt(&s, id), (3, 1));
    assert_eq!(s.player(P0).library.len(), 4);

    let delirious = cast_it(&FOUR_TYPES);
    assert_eq!(delirious.stack.len(), 2);
    // Past the Bears (mana value 2, not less) to the Shock.
    let s = resolve_top(&delirious);
    let card = offered(&s);
    assert_eq!(s.object(card).unwrap().card.oracle_id, Some(SHOCK));
    let declined = option(&s, P0, 0);
    assert_eq!(
        declined.player(P0).library.len(),
        4,
        "all four on the bottom"
    );
    assert_eq!(declined.stack.len(), 1);
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.find_on_battlefield(P0, &BLOODBRAID_MARAUDER).is_some());

    // The graveyard exiled in response: it had cascade when it was cast.
    let crypt = bf(&delirious, P0, &TORMODS_CRYPT);
    let i = ability_index(&delirious, crypt, "Exile target player");
    let s = activate(
        &delirious,
        P0,
        crypt,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &FOREST).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.object(offered(&s)).unwrap().card.oracle_id, Some(SHOCK));
}

#[test]
fn bloodbraid_marauder_counts_what_was_sacrificed_for_its_mana_and_cant_block() {
    let s = Scenario::new()
        .hand(P0, &[BLOODBRAID_MARAUDER])
        .battlefield(P0, &[LOTUS_PETAL, MOUNTAIN])
        .graveyard(P0, &THREE_TYPES)
        .library(P0, &[SHOCK, FOREST])
        .build();
    let petal = bf(&s, P0, &LOTUS_PETAL);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(petal, 0, Some(ManaType::Red)),
            ManaSource::new(mountain, 0, None),
        ],
        ..Payment::default()
    };
    let s = cast(&s, P0, &BLOODBRAID_MARAUDER, vec![], payment);
    assert_eq!(s.stack.len(), 2, "the Petal is the fourth type");

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOODBRAID_MARAUDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let marauder = bf(&s, P0, &BLOODBRAID_MARAUDER);
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step != Step::DeclareAttackers
    });
    assert!(try_declare_blocks(&s, P0, &[(marauder, bears)]).is_err());
}

#[test]
fn breyas_apprentice_makes_a_thopter_and_uses_artifacts() {
    let s = main_phase().hand(P0, &[BREYAS_APPRENTICE]).build();
    let s = resolve_stack(&put(&s, &BREYAS_APPRENTICE, vec![]));
    let thopter = tokens(&s, P0, "Thopter")[0];
    assert_eq!(pt(&s, thopter), (1, 1));
    assert!(s.has_keyword(thopter, Keyword::Flying));

    let s = Scenario::new()
        .battlefield(P0, &[BREYAS_APPRENTICE, ORNITHOPTER, GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN, SHOCK, SHOCK, SHOCK])
        .unknown_library(P1, 5)
        .build();
    let id = bf(&s, P0, &BREYAS_APPRENTICE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let i = ability_index(&s, id, "Choose one");
    let act_with = |sacrifice: ObjectId, mode: usize, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::activate(P0, id, i)
                .mode(mode)
                .targets(targets)
                .payment(sacrificing(sacrifice))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(act_with(bears, 0, vec![]).is_err(), "not an artifact");
    // Itself is an artifact too.
    let s2 = resolve_top(&act_with(id, 1, vec![obj(bears)]).unwrap());
    assert_eq!(pt(&s2, bears), (4, 2));
    assert!(!alive(&s2, id));
    let s1 = resolve_top(&act_with(thopter, 0, vec![]).unwrap());
    let land = exiled(&s1, &MOUNTAIN);
    let played = act(&s1, GameAction::play_land(P0, land).build());
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
    // Until the end of your next turn.
    let next = advance_until(&s1, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let land = exiled(&next, &MOUNTAIN);
    assert!(
        apply(
            &next,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// Calibrated Blast: no target as it's cast; once the nonland card is
/// revealed, its mana value is dealt to any target.
#[test]
fn calibrated_blast_targets_once_the_card_is_revealed() {
    let s = main_phase()
        .hand(P0, &[CALIBRATED_BLAST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &CALIBRATED_BLAST,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CALIBRATED_BLAST])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, MOUNTAIN, SERRA_ANGEL, SHOCK])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&put(&s, &CALIBRATED_BLAST, vec![]));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // The Angel is on the bottom with the lands by now.
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(Some(library[0]), find_in_library(&s, P0, &SHOCK));
    assert!(in_graveyard(&s, P0, &CALIBRATED_BLAST));
    let face = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(face.player(P1).life, 15);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(in_graveyard(&s, P1, &HILL_GIANT));

    // Only lands: nothing triggers.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CALIBRATED_BLAST])
        .library(P0, &[FOREST, MOUNTAIN])
        .build();
    let s = resolve_top(&put(&s, &CALIBRATED_BLAST, vec![]));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn calibrated_blast_flashes_back_and_is_exiled() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}{R}")
        .graveyard(P0, &[CALIBRATED_BLAST])
        .library(P0, &[SHOCK, FOREST])
        .build();
    let card = s.find_in_graveyard(P0, &CALIBRATED_BLAST).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    exiled(&s, &CALIBRATED_BLAST);
}

/// Captain Ripley Vance: the third spell, counting those cast before it
/// arrived; the counter first, then its power.
#[test]
fn captain_ripley_vance_fires_on_the_third_spell() {
    let s = main_phase()
        .hand(
            P0,
            &[SHOCK, SHOCK, CAPTAIN_RIPLEY_VANCE, SHOCK, SHOCK, SHOCK],
        )
        .build();
    let face = || vec![Target::Player(P1)];
    let s = resolve_stack(&put(&s, &SHOCK, face()));
    let s = resolve_stack(&put(&s, &CAPTAIN_RIPLEY_VANCE, vec![]));
    let id = bf(&s, P0, &CAPTAIN_RIPLEY_VANCE);
    assert_eq!(s.player(P1).life, 18);
    let s = put(&s, &SHOCK, face());
    let s = resolve_top(&choose_targets(&s, P0, face()));
    assert_eq!(pt(&s, id), (4, 3));
    assert_eq!(s.player(P1).life, 14, "its new power");
    let s = resolve_stack(&s);
    // The fourth does nothing.
    let s = put(&s, &SHOCK, face());
    assert_eq!(s.stack.len(), 1);

    // Killed in response: no counter, its power as it last existed.
    let s = main_phase()
        .battlefield(P0, &[CAPTAIN_RIPLEY_VANCE])
        .hand(P0, &[SHOCK, SHOCK, SHOCK, SHOCK])
        .build();
    let id = bf(&s, P0, &CAPTAIN_RIPLEY_VANCE);
    let s = resolve_stack(&put(&s, &SHOCK, face()));
    let s = resolve_stack(&put(&s, &SHOCK, face()));
    let s = choose_targets(&put(&s, &SHOCK, face()), P0, face());
    let s = resolve_top(&put(&s, &SHOCK, vec![obj(id)]));
    assert!(!alive(&s, id));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(resolve_top(&s).player(P1).life, 13);
}

#[test]
fn dragons_rage_channeler_surveils_and_turns_dragon_with_delirium() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DRAGONS_RAGE_CHANNELER])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .graveyard(P0, &[SHOCK, DIVINATION, HILL_GIANT])
        .library(P0, &[FOREST, FOREST])
        .build();
    let id = bf(&s, P0, &DRAGONS_RAGE_CHANNELER);
    assert_eq!(pt(&s, id), (1, 1));
    assert!(!s.has_keyword(id, Keyword::Flying));
    // A creature spell doesn't trigger it.
    let s = put(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = resolve_top(&put(&s, &SHOCK, vec![Target::Player(P1)]));
    let forest = s.player(P0).library[0];
    assert_eq!(pt(&keep_all(&s), id), (1, 1));
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(pt(&s, id), (3, 3));
    assert!(s.has_keyword(id, Keyword::Flying));

    // Attacks each combat if able, with delirium only.
    let attackers = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DRAGONS_RAGE_CHANNELER])
            .graveyard(P0, graveyard)
            .build();
        try_declare_attack(&s, P0, &[], P1)
    };
    assert!(attackers(&FOUR_TYPES).is_err());
    assert!(attackers(&THREE_TYPES).is_ok());
}

#[test]
fn faithless_salvaging_rummages_and_rebounds() {
    let s = main_phase()
        .hand(P0, &[FAITHLESS_SALVAGING, FOREST, MOUNTAIN])
        .build();
    let s = resolve_top(&put(&s, &FAITHLESS_SALVAGING, vec![]));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(in_graveyard(&s, P0, &FOREST));
    exiled(&s, &FAITHLESS_SALVAGING);
    // At the beginning of the next upkeep, free, then to the graveyard.
    let s = resolve_top(&to_upkeep_trigger(&s));
    let again = offered(&s);
    let declined = option(&s, P0, 0);
    exiled(&declined, &FAITHLESS_SALVAGING);
    let s = resolve_top(&cast_from(&s, P0, again, vec![], free()).unwrap());
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(in_graveyard(&s, P0, &FAITHLESS_SALVAGING));

    // An empty hand: still a card.
    let s = main_phase().hand(P0, &[FAITHLESS_SALVAGING]).build();
    let s = resolve_top(&put(&s, &FAITHLESS_SALVAGING, vec![]));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn fast_rummages_for_two_and_furious_sweeps_the_ground() {
    let s = main_phase()
        .hand(P0, &[FAST_FURIOUS, FOREST, MOUNTAIN])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, AIR_ELEMENTAL])
        .build();
    let card = s.find_in_hand(P0, &FAST_FURIOUS).unwrap();
    assert_eq!(s.object(card).unwrap().card.mana_value(), 8);
    let fast = resolve_top(&cast_first_half(&s, P0, &FAST_FURIOUS, vec![]));
    let forest = fast.find_in_hand(P0, &FOREST).unwrap();
    let fast = choose(&fast, P0, vec![forest]);
    assert_eq!(fast.player(P0).hand.len(), 3);
    assert_eq!(fast.player(P0).graveyard.len(), 2);

    let s = resolve_top(&try_cast_half(&s, P0, card, SplitHalf::Right, vec![], 0).unwrap());
    assert!(in_graveyard(&s, P0, &HILL_GIANT));
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 0);
    assert_eq!(s.player(P1).life, 20);

    // Fast is an instant, Furious a sorcery.
    let s = plenty(Scenario::new().step(Step::Upkeep), P0)
        .hand(P0, &[FAST_FURIOUS, FOREST])
        .build();
    let card = s.find_in_hand(P0, &FAST_FURIOUS).unwrap();
    assert!(try_cast_half(&s, P0, card, SplitHalf::Left, vec![], 0).is_ok());
    assert!(try_cast_half(&s, P0, card, SplitHalf::Right, vec![], 0).is_err());
}

#[test]
fn flame_blitz_burns_each_planeswalker_at_your_end_step() {
    let s = main_phase()
        .battlefield(P0, &[FLAME_BLITZ, CHANDRA_TORCH_OF_DEFIANCE, HILL_GIANT])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let s = through_end_step(&s);
    // Chandra (4) and Jace (3) are both gone.
    assert!(in_graveyard(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE));
    assert!(in_graveyard(&s, P1, &JACE_BELEREN));
    assert_eq!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().damage, 0);
    // Not at the opponent's.
    let s = main_phase()
        .active_player(P1)
        .battlefield(P0, &[FLAME_BLITZ])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &JACE_BELEREN).is_some());

    let s = main_phase().hand(P0, &[FLAME_BLITZ]).build();
    let s = resolve_top(&cycle(&s, P0, &FLAME_BLITZ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn flametongue_yearling_hits_as_hard_as_it_was_kicked() {
    let kicked_times = |times: u32, mana: u32| {
        let s = Scenario::new()
            .mana(P0, ManaType::Red, mana)
            .hand(P0, &[FLAMETONGUE_YEARLING, SHOCK])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .build();
        let payment = Payment {
            additional: vec![AdditionalCost::Kicker { times }],
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &FLAMETONGUE_YEARLING, vec![], payment)
    };
    assert!(kicked_times(2, 5).is_err());
    let s = resolve_top(&kicked_times(2, 6).unwrap());
    let id = bf(&s, P0, &FLAMETONGUE_YEARLING);
    assert_eq!(pt(&s, id), (4, 3));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));

    let s = resolve_top(&kicked_times(0, 2).unwrap());
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(s.object(giant).unwrap().damage, 2);

    // Killed in response: its power as it last existed, counters included.
    let s = resolve_top(&kicked_times(1, 5).unwrap());
    let id = bf(&s, P0, &FLAMETONGUE_YEARLING);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    let s = resolve_top(&put(&s, &SHOCK, vec![obj(id)]));
    assert!(!alive(&s, id));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &HILL_GIANT));

    // Alone on the battlefield, it must target itself.
    let s = pool_for(Scenario::new(), P0, "{R}{R}")
        .hand(P0, &[FLAMETONGUE_YEARLING])
        .build();
    let s = resolve_top(&put(&s, &FLAMETONGUE_YEARLING, vec![]));
    let id = bf(&s, P0, &FLAMETONGUE_YEARLING);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(id)])
    } else {
        s
    };
    assert!(in_graveyard(&resolve_top(&s), P0, &FLAMETONGUE_YEARLING));
}

fn evoking(s: &GameState, card: &OracleId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Evoke),
        additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    }
}

/// Fury: evoked by exiling another red card, it's sacrificed, its 4 damage
/// dealt all the same.
#[test]
fn fury_evokes_for_a_red_card() {
    let s = Scenario::new()
        .hand(P0, &[FURY, SHOCK, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, JACE_BELEREN])
        .build();
    let try_with = |card: &OracleId| try_cast(&s, P0, &FURY, vec![], evoking(&s, card));
    assert!(try_with(&GRIZZLY_BEARS).is_err(), "not red");
    assert!(try_with(&FURY).is_err(), "it's on the stack");
    let s = resolve_top(&try_with(&SHOCK).unwrap());
    exiled(&s, &SHOCK);
    let giant = bf(&s, P1, &HILL_GIANT);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let no = |targets: Vec<Target>| {
        let player = P0;
        apply(
            &s,
            GameAction::ChooseTargets { player, targets },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(no(vec![obj(giant); 5]), "4 damage, not 5");
    assert!(no(vec![Target::Player(P1); 4]));
    assert!(!no(vec![]), "any number, none included");
    let s = choose_targets(&s, P0, vec![obj(giant), obj(giant), obj(giant), obj(jace)]);
    assert_eq!(s.stack.len(), 2, "the damage and the sacrifice");
    let s = resolve_stack(&s);
    assert!(in_graveyard(&s, P0, &FURY));
    assert!(in_graveyard(&s, P1, &HILL_GIANT));
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 2);
}

/// Fury cast for its mana cost stays; a target gone by then takes its share
/// of the damage with it.
#[test]
fn fury_hard_cast_stays_and_keeps_its_division() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FURY, SHOCK])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&put(&s, &FURY, vec![]));
    let fury = bf(&s, P0, &FURY);
    assert!(s.has_keyword(fury, Keyword::DoubleStrike));
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P0, vec![obj(bears), obj(bears), obj(giant), obj(giant)]);
    assert_eq!(s.stack.len(), 1, "no evoke");
    let s = resolve_top(&put(&s, &SHOCK, vec![obj(bears)]));
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(alive(&s, fury));
}

#[test]
fn gargadon_waits_four_turns_and_tramples_in_with_haste() {
    let s = pool_for(Scenario::new(), P0, "{1}{R}")
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .hand(P0, &[GARGADON])
        .build();
    let s = suspend(&s, &GARGADON);
    let time = |s: &GameState| {
        let card = exiled(s, &GARGADON);
        s.object(card).unwrap().counter(&CounterKind::time())
    };
    assert_eq!(time(&s), 4);
    let s = time_passes(&s, 3);
    assert_eq!(time(&s), 1);
    let s = time_passes(&s, 1);
    let declined = option(&s, P0, 0);
    assert_eq!(time(&declined), 0);
    let s = resolve_stack(&cast_from(&s, P0, offered(&s), vec![], free()).unwrap());
    let id = bf(&s, P0, &GARGADON);
    assert_eq!(pt(&s, id), (7, 5));
    assert!(s.has_keyword(id, Keyword::Haste));
    assert!(s.has_keyword(id, Keyword::Trample));
}

/// Glimpse of Tomorrow, exiled with its last time counter, `before` P0's
/// turn ends: cast free at P0's next upkeep, before any draw.
fn glimpse(scenario: Scenario, before: impl Fn(&GameState) -> GameState) -> GameState {
    let s = plenty(scenario, P0)
        .exile(P0, &[GLIMPSE_OF_TOMORROW])
        .counters(P0, &GLIMPSE_OF_TOMORROW, CounterKind::time(), 1)
        .unknown_library(P1, 3)
        .build();
    let s = time_passes(&before(&s), 1);
    cast_from(&s, P0, offered(&s), vec![], free()).unwrap()
}

#[test]
fn glimpse_of_tomorrow_is_only_suspended() {
    let s = pool_for(Scenario::new(), P0, "{R}{R}")
        .hand(P0, &[GLIMPSE_OF_TOMORROW])
        .build();
    let card = s.find_in_hand(P0, &GLIMPSE_OF_TOMORROW).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    assert!(
        s.object(card).unwrap().card.mana_value() == 0
            && s.objects_matching(&ObjectFilter::card_in_hand().color(Color::Red), P0, None)
                .contains(&card)
    );
    let s = suspend(&s, &GLIMPSE_OF_TOMORROW);
    let card = exiled(&s, &GLIMPSE_OF_TOMORROW);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 3);
}

/// Glimpse of Tomorrow: every permanent you own, whoever controls it; the
/// Auras after the others.
#[test]
fn glimpse_of_tomorrow_returns_non_auras_then_auras() {
    let s = glimpse(
        Scenario::new()
            .hand(P0, &[DRAGON_FODDER, HARMLESS_OFFERING])
            .battlefield(P0, &[FOREST, SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS),
        |s| {
            let s = resolve_top(&put(s, &DRAGON_FODDER, vec![]));
            let angel = bf(&s, P0, &SERRA_ANGEL);
            give_away(&s, P0, angel)
        },
    );
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&s);
    // The Angel, theirs a moment ago, is back under its owner's control by
    // the time the Aura asks what to enchant (303.4f).
    let angel = bf(&s, P0, &SERRA_ANGEL);
    bf(&s, P0, &FOREST);
    assert!(alive(&s, bears), "not yours");
    assert!(tokens(&s, P0, "Goblin").is_empty());
    let Some(Decision::ChooseEnchanted { candidates, .. }) = &s.pending else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates, &[bears, angel]);
    let s = choose(&s, P0, vec![angel]);
    let aura = bf(&s, P0, &PACIFISM);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(angel));
    assert!(in_graveyard(&s, P0, &GLIMPSE_OF_TOMORROW));
    assert_eq!(s.player(P0).library.len(), 0);
}

/// Glimpse of Tomorrow reveals as many cards as permanents were shuffled
/// away; what isn't a permanent card goes to the bottom.
#[test]
fn glimpse_of_tomorrow_puts_the_rest_on_the_bottom() {
    for seed in 0..5 {
        let s = glimpse(
            Scenario::new()
                .seed(seed)
                .library(P0, &[SHOCK; 4])
                .battlefield(P0, &[FOREST, SERRA_ANGEL, HILL_GIANT]),
            GameState::clone,
        );
        check_bottom(&resolve_top(&s), 7, 3);
    }
}

/// Of `cards` cards in P0's library, the Forest, the Angel and the Giant
/// among them, `revealed` were revealed.
fn check_bottom(s: &GameState, cards: usize, revealed: usize) {
    let library = &s.player(P0).library;
    let back = [FOREST, SERRA_ANGEL, HILL_GIANT]
        .iter()
        .filter(|c| s.find_on_battlefield(P0, c).is_some())
        .count();
    assert_eq!(library.len(), cards - back);
    let shock = |id: &ObjectId| s.object(*id).unwrap().card.oracle_id == Some(SHOCK);
    let bottom = &library[cards - revealed..];
    assert_eq!(bottom.len(), revealed - back);
    assert!(bottom.iter().all(shock), "{:?}", s.log);
}

/// Ruling: tokens shuffled away count toward the number of cards revealed,
/// but aren't among them.
#[test]
fn glimpse_of_tomorrow_counts_tokens_but_doesnt_reveal_them() {
    for seed in 0..5 {
        let s = glimpse(
            Scenario::new()
                .seed(seed)
                .hand(P0, &[DRAGON_FODDER])
                .library(P0, &[SHOCK; 6])
                .battlefield(P0, &[FOREST, SERRA_ANGEL, HILL_GIANT]),
            |s| resolve_top(&put(s, &DRAGON_FODDER, vec![])),
        );
        check_bottom(&resolve_top(&s), 9, 5);
    }
}

/// An Aura revealed with nothing it could enchant stays in the library
/// (303.4g).
#[test]
fn glimpse_of_tomorrow_leaves_an_aura_with_nothing_to_enchant() {
    let s = glimpse(Scenario::new().hand(P0, &[DRAGON_FODDER, PACIFISM]), |s| {
        let s = resolve_top(&put(s, &DRAGON_FODDER, vec![]));
        let goblin = tokens(&s, P0, "Goblin")[0];
        resolve_top(&put(&s, &PACIFISM, vec![obj(goblin)]))
    });
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_none());
    assert!(find_in_library(&s, P0, &PACIFISM).is_some());
}

/// Goblin Traprunner: three flips it calls, a tapped attacking Goblin for
/// each won; "whenever you win a coin flip" sees each.
#[test]
fn goblin_traprunner_wins_a_goblin_a_flip() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GOBLIN_TRAPRUNNER, TAVERN_SCOUNDREL])
            .build();
        let id = bf(&s, P0, &GOBLIN_TRAPRUNNER);
        let s = resolve_top(&attack(&s, P0, &[id], P1));
        let goblins = tokens(&s, P0, "Goblin");
        assert!(goblins.len() <= 3);
        seen.insert(goblins.len());
        for g in &goblins {
            let o = s.object(*g).unwrap();
            assert!(o.tapped);
            assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
            assert_eq!(pt(&s, *g), (1, 1));
        }
        let s = resolve_stack(&s);
        assert_eq!(tokens(&s, P0, "Treasure").len(), 2 * goblins.len());
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P1).life, 16 - goblins.len() as i32);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![0, 1, 2, 3]);
}

#[test]
fn gouged_zealot_hits_the_defenders_creatures_with_delirium() {
    let attacking = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GOUGED_ZEALOT, GRIZZLY_BEARS, TORMODS_CRYPT])
            .battlefield(P1, &[LLANOWAR_ELVES, HILL_GIANT])
            .graveyard(P0, graveyard)
            .build();
        let id = bf(&s, P0, &GOUGED_ZEALOT);
        assert!(s.has_keyword(id, Keyword::Reach));
        attack(&s, P0, &[id], P1)
    };
    assert!(attacking(&THREE_TYPES).stack.is_empty());
    let delirious = attacking(&FOUR_TYPES);
    let s = resolve_top(&delirious);
    assert!(in_graveyard(&s, P1, &LLANOWAR_ELVES));
    assert_eq!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().damage, 1);
    assert_eq!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().damage, 0);
    // Delirium lost by the time it resolves: nothing.
    let me = vec![Target::Player(P0)];
    let s = use_ability(&delirious, P0, &TORMODS_CRYPT, "Exile target player", me).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
}

/// Harmonic Prodigy: prowess, and the triggered abilities of your Shamans
/// and other Wizards trigger twice: not its own, others', or an opponent's.
#[test]
fn harmonic_prodigy_doubles_shamans_and_other_wizards() {
    let s = main_phase()
        .battlefield(P0, &[HARMONIC_PRODIGY, GUTTERSNIPE])
        .battlefield(P1, &[GUTTERSNIPE])
        .hand(
            P0,
            &[ELVISH_VISIONARY, MERCHANT_OF_SECRETS, WALL_OF_OMENS, SHOCK],
        )
        .build();
    let id = bf(&s, P0, &HARMONIC_PRODIGY);
    let hand = |s: &GameState| s.player(P0).hand.len();
    // Its own prowess once; Guttersnipe (a Goblin Shaman) twice.
    let t = put(&s, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(t.stack.len(), 4);
    let t = resolve_stack(&t);
    assert_eq!(pt(&t, id), (2, 4));
    assert_eq!(t.player(P1).life, 20 - 2 - 4);
    // Elvish Visionary (a Shaman) draws twice, Merchant of Secrets (a
    // Wizard) too, Wall of Omens (neither) once.
    let t = resolve_stack(&put(&s, &ELVISH_VISIONARY, vec![]));
    assert_eq!(hand(&t), 3 + 2);
    let t = resolve_stack(&put(&s, &MERCHANT_OF_SECRETS, vec![]));
    assert_eq!(hand(&t), 3 + 2);
    let t = resolve_stack(&put(&s, &WALL_OF_OMENS, vec![]));
    assert_eq!(hand(&t), 3 + 1);
}

/// Two Harmonic Prodigies: each is "another Wizard" to the other.
#[test]
fn harmonic_prodigies_double_each_others_prowess() {
    let s = main_phase()
        .battlefield(P0, &[HARMONIC_PRODIGY, HARMONIC_PRODIGY])
        .hand(P0, &[SHOCK])
        .build();
    let s = resolve_stack(&put(&s, &SHOCK, vec![Target::Player(P1)]));
    for id in s.find_all_on_battlefield(P0, &HARMONIC_PRODIGY) {
        assert_eq!(pt(&s, id), (3, 5));
    }
}

#[test]
fn kaleidoscorch_counts_the_colors_spent() {
    let face = || vec![Target::Player(P1)];
    for (green, damage) in [(1, 2), (0, 1)] {
        let s = Scenario::new()
            .mana(P0, ManaType::Red, 2 - green)
            .mana(P0, ManaType::Green, green)
            .hand(P0, &[KALEIDOSCORCH])
            .build();
        let s = resolve_top(&put(&s, &KALEIDOSCORCH, face()));
        assert_eq!(s.player(P1).life, 20 - damage);
    }
    use ManaType::*;
    let s = [White, Blue, Black, Red, Green]
        .into_iter()
        .fold(Scenario::new(), |s, m| s.mana(P0, m, 1))
        .graveyard(P0, &[KALEIDOSCORCH])
        .build();
    let card = s.find_in_graveyard(P0, &KALEIDOSCORCH).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, face(), flashback()).unwrap());
    assert_eq!(s.player(P1).life, 15);
    exiled(&s, &KALEIDOSCORCH);
}

#[test]
fn lightning_spear_gives_trample_and_can_be_thrown() {
    let s = main_phase()
        .battlefield(P0, &[LIGHTNING_SPEAR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let spear = bf(&s, P0, &LIGHTNING_SPEAR);
    let equip = s
        .abilities_of(spear)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let on_it = vec![obj(bears)];
    let s = activate(&s, P0, spear, equip, on_it, Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let thrown = use_ability(&s, P0, &LIGHTNING_SPEAR, "3 damage", vec![obj(giant)]).unwrap();
    assert!(in_graveyard(&thrown, P0, &LIGHTNING_SPEAR));
    assert_eq!(pt(&thrown, bears), (2, 2));
    assert!(in_graveyard(&resolve_top(&thrown), P1, &HILL_GIANT));
}

#[test]
fn mine_collapse_costs_a_mountain_on_your_turn_only() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .hand(P0, &[MINE_COLLAPSE])
            .battlefield(P0, &[MOUNTAIN, FOREST])
            .battlefield(P1, &[SERRA_ANGEL, JACE_BELEREN, MOUNTAIN])
            .build()
    };
    let pay_with = |land: ObjectId| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::default()
    };
    let s = position(P0);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let try_it = |targets: Vec<Target>, land: ObjectId| {
        try_cast(&s, P0, &MINE_COLLAPSE, targets, pay_with(land))
    };
    assert!(try_it(vec![obj(angel)], bf(&s, P0, &FOREST)).is_err());
    assert!(try_it(vec![obj(angel)], bf(&s, P1, &MOUNTAIN)).is_err());
    assert!(try_it(vec![Target::Player(P1)], mountain).is_err());
    let t = resolve_top(&try_it(vec![obj(angel)], mountain).unwrap());
    assert!(in_graveyard(&t, P1, &SERRA_ANGEL));
    assert!(in_graveyard(&t, P0, &MOUNTAIN));
    let t = resolve_top(&try_it(vec![obj(jace)], mountain).unwrap());
    assert!(in_graveyard(&t, P1, &JACE_BELEREN));

    // The opponent's turn: only for its mana cost.
    let s = act(&position(P1), GameAction::pass(P1));
    let angel = vec![obj(bf(&s, P1, &SERRA_ANGEL))];
    let mountain = bf(&s, P0, &MOUNTAIN);
    assert!(try_cast(&s, P0, &MINE_COLLAPSE, angel, pay_with(mountain)).is_err());
    let s = plenty(Scenario::new().active_player(P1), P0)
        .hand(P0, &[MINE_COLLAPSE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let angel = vec![obj(bf(&s, P1, &SERRA_ANGEL))];
    let s = resolve_top(&put(&s, &MINE_COLLAPSE, angel));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

/// Mount Velus Manticore: X is the discarded card's card types; the target
/// is chosen once it's discarded, and there's none if it isn't.
#[test]
fn mount_velus_manticore_deals_a_damage_per_card_type() {
    let at_combat = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MOUNT_VELUS_MANTICORE])
            .hand(P0, hand)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
        assert_eq!(s.stack.len(), 1);
        resolve_top(&s)
    };
    // Dryad Arbor is a land creature, a Manticore an enchantment creature,
    // the split card an instant and a sorcery.
    for (card, damage) in [
        (DRYAD_ARBOR, 2),
        (MOUNT_VELUS_MANTICORE, 2),
        (FAST_FURIOUS, 2),
        (SHOCK, 1),
    ] {
        let s = at_combat(&[card.clone(), SWAMP]);
        let c = s.find_in_hand(P0, &card).unwrap();
        let s = choose(&s, P0, vec![c]);
        assert!(in_graveyard(&s, P0, &card));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
        assert_eq!(s.player(P1).life, 20 - damage, "{card}");
    }
    let s = at_combat(&[SHOCK, SWAMP]);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// A card with madness is discarded into exile, its types counted there.
#[test]
fn mount_velus_manticore_counts_a_card_discarded_into_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNT_VELUS_MANTICORE])
        .hand(P0, &[BLAZING_ROOTWALLA, SWAMP])
        .build();
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat
    }));
    let c = s.find_in_hand(P0, &BLAZING_ROOTWALLA).unwrap();
    let s = choose(&s, P0, vec![c]);
    let mut s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    // Madness and the damage, whichever is on top.
    while !s.stack.is_empty() {
        s = resolve_top(&s);
        if s.pending.is_some() {
            s = cast_madness(&s);
        }
    }
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P0, &BLAZING_ROOTWALLA).is_some());
}

/// Ragavan: a Treasure, and the top card of the damaged player's library to
/// cast (a land can't be) until end of turn.
#[test]
fn ragavan_steals_a_spell_and_makes_a_treasure() {
    let hit = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[RAGAVAN_NIMBLE_PILFERER, MOUNTAIN])
            .library(P1, &[top, FOREST, FOREST])
            .library(P0, &[FOREST; 4])
            .build();
        let id = bf(&s, P0, &RAGAVAN_NIMBLE_PILFERER);
        resolve_stack(&hit_unblocked(&s, id))
    };
    let s = hit(SHOCK);
    assert_eq!(s.player(P1).life, 18);
    let treasure = tokens(&s, P0, "Treasure");
    assert_eq!(treasure.len(), 1);
    let card = exiled(&s, &SHOCK);
    let face = || vec![Target::Player(P1)];
    // Its cost is still to be paid.
    assert!(cast_from(&s, P0, card, face(), Payment::default()).is_err());
    let payment = Payment {
        mana_sources: vec![ManaSource::new(treasure[0], 0, Some(ManaType::Red))],
        ..Payment::default()
    };
    let cast_it = resolve_top(&cast_from(&s, P0, card, face(), payment).unwrap());
    assert_eq!(cast_it.player(P1).life, 16);
    assert!(in_graveyard(&cast_it, P1, &SHOCK), "its owner's graveyard");
    // Not the next turn.
    let later = advance_until(&s, |s| {
        s.turn.number > 1 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    let later = act(&later, GameAction::pass(P1));
    let mountain = Payment::tap(&[bf(&later, P0, &MOUNTAIN)]);
    assert!(cast_from(&later, P0, exiled(&later, &SHOCK), face(), mountain).is_err());

    // A land can't be played: "cast", not "play".
    let s = hit(MOUNTAIN);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let land = exiled(&s, &MOUNTAIN);
    let play = GameAction::play_land(P0, land).build();
    assert!(apply(&s, play, &ApplyFlags::NONE).is_err());

    // An empty library: a Treasure anyway.
    let s = Scenario::new()
        .battlefield(P0, &[RAGAVAN_NIMBLE_PILFERER])
        .build();
    let id = bf(&s, P0, &RAGAVAN_NIMBLE_PILFERER);
    let s = resolve_stack(&hit_unblocked(&s, id));
    assert_eq!(tokens(&s, P0, "Treasure").len(), 1);
}

#[test]
fn ragavan_dashes_and_goes_home() {
    let s = pool_for(Scenario::new(), P0, "{1}{R}")
        .hand(P0, &[RAGAVAN_NIMBLE_PILFERER])
        .build();
    let dash = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let hard = resolve_top(&put(&s, &RAGAVAN_NIMBLE_PILFERER, vec![]));
    let id = bf(&hard, P0, &RAGAVAN_NIMBLE_PILFERER);
    assert!(!hard.has_keyword(id, Keyword::Haste));
    let hard = through_end_step(&hard);
    assert!(alive(&hard, id));

    let s = resolve_top(&cast(&s, P0, &RAGAVAN_NIMBLE_PILFERER, vec![], dash));
    let id = bf(&s, P0, &RAGAVAN_NIMBLE_PILFERER);
    assert!(s.has_keyword(id, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &RAGAVAN_NIMBLE_PILFERER).is_some());
}

#[test]
fn revolutionist_returns_a_spell_even_for_its_madness_cost() {
    let s = discard(
        pool_for(Scenario::new(), P0, "{3}{R}")
            .hand(P0, &[REVOLUTIONIST])
            .graveyard(P0, &[SHOCK, DIVINATION, GRIZZLY_BEARS])
            .graveyard(P1, &[LIGHTNING_BOLT]),
        &REVOLUTIONIST,
    );
    let s = resolve_top(&cast_madness(&s));
    assert!(s.find_on_battlefield(P0, &REVOLUTIONIST).is_some());
    let no = |card: ObjectId| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(card)],
        };
        apply(&s, action, &ApplyFlags::NONE).is_err()
    };
    assert!(no(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()));
    assert!(no(s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap()));
    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(divination)]));
    assert!(s.find_in_hand(P0, &DIVINATION).is_some());
}

#[test]
fn skophos_reaver_is_stronger_on_your_turn_and_has_madness() {
    for (active, power) in [(P0, 4), (P1, 2)] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[SKOPHOS_REAVER])
            .build();
        assert_eq!(pt(&s, bf(&s, P0, &SKOPHOS_REAVER)), (power, 3));
    }
    let s = discard(
        pool_for(Scenario::new(), P0, "{1}{R}").hand(P0, &[SKOPHOS_REAVER]),
        &SKOPHOS_REAVER,
    );
    assert!(in_graveyard(&option(&s, P0, 0), P0, &SKOPHOS_REAVER));
    let s = resolve_stack(&cast_madness(&s));
    assert!(s.find_on_battlefield(P0, &SKOPHOS_REAVER).is_some());
}

#[test]
fn slag_strider_costs_less_and_throws_artifacts() {
    let position = |generic: u32, artifacts: &[OracleId]| {
        let s = Scenario::new()
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, generic)
            .hand(P0, &[SLAG_STRIDER])
            .battlefield(P0, artifacts)
            .battlefield(P1, &[ORNITHOPTER])
            .build();
        try_cast(&s, P0, &SLAG_STRIDER, vec![], Payment::from_pool())
    };
    let two = [ORNITHOPTER, BONESPLITTER];
    assert!(position(3, &two).is_ok());
    assert!(position(2, &two).is_err(), "only yours count");
    let six = [ORNITHOPTER; 6];
    assert!(position(0, &six).is_ok(), "never less than {{R}}{{R}}");

    let s = main_phase()
        .battlefield(P0, &[SLAG_STRIDER, BONESPLITTER])
        .build();
    let id = bf(&s, P0, &SLAG_STRIDER);
    let i = ability_index(&s, id, "1 damage");
    let throw =
        |what: ObjectId| activate(&s, P0, id, i, vec![Target::Player(P1)], sacrificing(what));
    assert!(throw(id).is_err(), "it isn't an artifact");
    let s = resolve_top(&throw(bf(&s, P0, &BONESPLITTER)).unwrap());
    assert_eq!(s.player(P1).life, 19);
}

/// Spreading Insurrection: an opponent's creature, untapped and hasty until
/// end of turn, and another for each spell cast before it.
#[test]
fn spreading_insurrection_storms() {
    let s = main_phase()
        .hand(P0, &[SHOCK, SPREADING_INSURRECTION])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield_tapped(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let mine = try_cast(
        &s,
        P0,
        &SPREADING_INSURRECTION,
        vec![obj(elves)],
        Payment::from_pool(),
    );
    assert!(mine.is_err());
    let alone = put(&s, &SPREADING_INSURRECTION, vec![obj(giant)]);
    let alone = resolve_stack(&alone);
    assert_eq!(alone.object(angel).unwrap().controller, P1);

    let s = resolve_top(&put(&s, &SHOCK, vec![Target::Player(P1)]));
    let s = put(&s, &SPREADING_INSURRECTION, vec![obj(giant)]);
    // Storm: one copy, for which new targets may be chosen.
    let s = choose_targets(&resolve_top(&s), P0, vec![obj(angel)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    for id in [giant, angel] {
        let o = s.object(id).unwrap();
        assert_eq!(o.controller, P0);
        assert!(!o.tapped);
        assert!(s.has_keyword(id, Keyword::Haste));
    }
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

#[test]
fn strike_it_rich_makes_a_treasure_twice() {
    let s = pool_for(Scenario::new(), P0, "{2}{R}{R}")
        .hand(P0, &[STRIKE_IT_RICH])
        .build();
    let s = resolve_top(&put(&s, &STRIKE_IT_RICH, vec![]));
    assert_eq!(tokens(&s, P0, "Treasure").len(), 1);
    let card = s.find_in_graveyard(P0, &STRIKE_IT_RICH).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(tokens(&s, P0, "Treasure").len(), 2);
    exiled(&s, &STRIKE_IT_RICH);
}

#[test]
fn tavern_scoundrel_gambles_other_permanents() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = pool_for(Scenario::new().seed(seed), P0, "{1}")
            .battlefield(P0, &[TAVERN_SCOUNDREL, FOREST])
            .build();
        let id = bf(&s, P0, &TAVERN_SCOUNDREL);
        let i = ability_index(&s, id, "Flip a coin");
        assert!(activate(&s, P0, id, i, vec![], sacrificing(id)).is_err());
        let forest = bf(&s, P0, &FOREST);
        let s = activate(&s, P0, id, i, vec![], sacrificing(forest)).unwrap();
        assert!(in_graveyard(&s, P0, &FOREST));
        seen.insert(tokens(&resolve_stack(&s), P0, "Treasure").len());
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![0, 2]);
}

/// Unholy Heat: 2, or 6 with delirium; itself still on the stack, it isn't
/// one of the card types.
#[test]
fn unholy_heat_burns_hotter_with_delirium() {
    let burn = |graveyard: &[OracleId]| {
        let s = pool_for(Scenario::new(), P0, "{R}")
            .hand(P0, &[UNHOLY_HEAT])
            .battlefield(P1, &[COLOSSAL_DREADMAW, JACE_BELEREN])
            .graveyard(P0, graveyard)
            .build();
        let face = vec![Target::Player(P1)];
        assert!(try_cast(&s, P0, &UNHOLY_HEAT, face, Payment::from_pool()).is_err());
        let maw = bf(&s, P1, &COLOSSAL_DREADMAW);
        (resolve_top(&put(&s, &UNHOLY_HEAT, vec![obj(maw)])), maw)
    };
    assert!(in_graveyard(&burn(&FOUR_TYPES).0, P1, &COLOSSAL_DREADMAW));
    // Three types, none an instant: the Heat would be the fourth.
    let (s, maw) = burn(&[DIVINATION, GRIZZLY_BEARS, FOREST]);
    assert_eq!(s.object(maw).unwrap().damage, 2);
}

#[test]
fn viashino_lashclaw_gives_your_creatures_haste() {
    let s = main_phase()
        .battlefield(P0, &[VIASHINO_LASHCLAW, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let id = bf(&s, P0, &VIASHINO_LASHCLAW);
    let i = ability_index(&s, id, "haste");
    assert!(activate(&s, P0, id, i, vec![], Payment::default()).is_err());
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &FOREST).unwrap(),
        )],
        ..Payment::default()
    };
    let s = activate(&s, P0, id, i, vec![], payment).unwrap();
    assert!(in_graveyard(&s, P0, &FOREST));
    let s = resolve_top(&s);
    assert!(s.has_keyword(id, Keyword::Haste));
    assert!(s.has_keyword(bf(&s, P0, &HILL_GIANT), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &SERRA_ANGEL), Keyword::Haste));
    // A creature that comes later doesn't (611.2c).
    let s = resolve_top(&put(&s, &GRIZZLY_BEARS, vec![]));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Haste));
}

/// Obsidian Charmaw: {1} less for each land the opponent controls that could
/// produce {C}, tapped ones too; it destroys a nonbasic land of theirs.
#[test]
fn obsidian_charmaw_costs_less_and_destroys_a_nonbasic_land() {
    let with_red = |red: u32| {
        Scenario::new()
            .hand(P0, &[OBSIDIAN_CHARMAW])
            .battlefield(P0, &[WASTES, ADARKAR_WASTES])
            .battlefield(P1, &[WASTES, FOREST, MANA_CONFLUENCE, SOL_RING])
            .battlefield_tapped(P1, &[ADARKAR_WASTES])
            .mana(P0, ManaType::Red, red)
            .build()
    };
    let paid = |s: &GameState| try_cast(s, P0, &OBSIDIAN_CHARMAW, vec![], Payment::from_pool());
    assert!(
        paid(&with_red(2)).is_err(),
        "two of their lands: {{1}}{{R}}{{R}}"
    );
    let s = resolve_top(&paid(&with_red(3)).unwrap());
    let charmaw = bf(&s, P0, &OBSIDIAN_CHARMAW);
    assert!(s.has_keyword(charmaw, Keyword::Flying));
    let refused = |s: &GameState, target: ObjectId| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(target)],
        };
        apply(s, action, &ApplyFlags::NONE).is_err()
    };
    for (player, card) in [(P1, &WASTES), (P1, &SOL_RING), (P0, &ADARKAR_WASTES)] {
        assert!(refused(&s, bf(&s, player, card)), "{card}");
    }
    let s = choose_targets(&s, P0, vec![obj(bf(&s, P1, &MANA_CONFLUENCE))]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &MANA_CONFLUENCE));
}

/// Every target of the spell with this name on the stack, in stack order.
fn aimed(s: &GameState, name: &str) -> Vec<Vec<Target>> {
    s.stack
        .iter()
        .filter(|e| {
            s.object(e.source_object())
                .is_some_and(|o| o.card.name == name)
        })
        .map(|e| e.targets.clone())
        .collect()
}

/// On P0's turn, P1 casts `spell` at `targets` and P0 answers with Chef's
/// Kiss, which resolves, the random choices going by `seed`.
fn kissed(s: &GameState, spell: &OracleId, targets: Vec<Target>, seed: u64) -> GameState {
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, spell, targets, Payment::from_pool());
    let on = obj(s.stack[0].source_object());
    let s = act(&s, GameAction::pass(P1));
    resolve_top(&cast(&s, P0, &CHEFS_KISS, vec![on], Payment::from_pool()))
}

#[test]
fn chefs_kiss_takes_a_bolt_and_its_copy_elsewhere_at_random() {
    let s = main_phase()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .hand(P0, &[CHEFS_KISS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let maw = obj(bf(&s, P1, &COLOSSAL_DREADMAW));
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..24 {
        let s = kissed(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)], seed);
        let targets = aimed(&s, "Lightning Bolt");
        assert_eq!(targets.len(), 2, "the spell and the copy");
        assert!(s.stack.iter().all(|e| e.controller == P0));
        for t in &targets {
            assert!(*t == [maw] || *t == [Target::Player(P1)], "{t:?}");
        }
        seen.insert(format!("{targets:?}"));
        // The copy wasn't cast (ruling): the Bolt and the Kiss were.
        assert_eq!(s.spells_cast_this_turn(&ObjectFilter::spell(), P0, None), 2);
    }
    assert_eq!(seen.len(), 4, "each on its own");
}

/// Nothing else to target (a player with hexproof, rulings): both spells
/// stay as they are, and still resolve.
#[test]
fn chefs_kiss_leaves_a_target_with_nowhere_else_to_go() {
    let s = main_phase()
        .battlefield(P1, &[LEYLINE_OF_SANCTITY])
        .hand(P0, &[CHEFS_KISS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = kissed(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)], 1);
    assert_eq!(
        aimed(&s, "Lightning Bolt"),
        vec![vec![Target::Player(P0)]; 2]
    );
    assert_eq!(resolve_stack(&s).player(P0).life, 14);
}

/// It targets only a spell with a single permanent or player as target.
#[test]
fn chefs_kiss_needs_a_spell_with_one_target() {
    let s = main_phase()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[CHEFS_KISS, DIVINATION, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let untargeted = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    let on = obj(untargeted.stack[0].source_object());
    let kiss = |s: &GameState, on| try_cast(s, P0, &CHEFS_KISS, vec![on], Payment::from_pool());
    assert!(kiss(&untargeted, on).is_err());
    // A spell you control will do.
    let giant = obj(bf(&s, P0, &HILL_GIANT));
    let bolt = cast(&s, P0, &LIGHTNING_BOLT, vec![giant], Payment::from_pool());
    let on = obj(bolt.stack[0].source_object());
    let s = resolve_top(&kiss(&bolt, on).unwrap());
    assert_eq!(
        aimed(&s, "Lightning Bolt"),
        vec![vec![Target::Player(P1)]; 2]
    );
}

/// "Flip three coins" is one instruction: with Edgar, King of Figaro all
/// three are the turn's first flips, and are won (rule 705.3).
#[test]
fn goblin_traprunner_flips_three_coins_at_once() {
    for seed in 0..5 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GOBLIN_TRAPRUNNER, EDGAR_KING_OF_FIGARO])
            .build();
        let s = attack(&s, P0, &[bf(&s, P0, &GOBLIN_TRAPRUNNER)], P1);
        assert_eq!(tokens(&resolve_top(&s), P0, "Goblin").len(), 3);
    }
}

// ----- Galvanic Relay -----

/// The exiled cards, one for the spell and one for each storm copy, can be
/// played during your next turn only: not this turn, nor the opponent's.
#[test]
fn galvanic_relay_plays_its_cards_next_turn_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, GALVANIC_RELAY])
        .library(P0, &[SHOCK, MOUNTAIN, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&put_on_stack(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    let s = put_on_stack(&s, &GALVANIC_RELAY, vec![]);
    let s = resolve_stack(&s);
    assert_eq!(
        exiled_owned_by(&s, P0).len(),
        2,
        "itself and its storm copy"
    );
    let shock = |s: &GameState, pay: Payment| {
        cast_from(s, P0, exiled(s, &SHOCK), vec![Target::Player(P1)], pay)
    };
    let land = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, exiled(s, &MOUNTAIN)).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(s.player(P0).mana_pool.total() > 0);
    assert!(shock(&s, Payment::from_pool()).is_err(), "not this turn");
    assert!(land(&s).is_err());
    let source = bf(&s, P0, &MOUNTAIN);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
    assert!(shock(&s, Payment::tap(&[source])).is_err(), "not theirs");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    assert!(
        shock(&s, Payment::tap(&[source])).is_ok(),
        "an instant, any time"
    );
    assert!(land(&s).is_err(), "the usual timing");
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let played = land(&s).unwrap();
    assert!(shock(&played, Payment::tap(&[source])).is_ok(), "both");
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
    assert!(shock(&s, Payment::tap(&[source])).is_err(), "it's over");
}

/// Casts the card from hand, paying from the pool, without resolving it.
fn put_on_stack(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

/// Each is "another Wizard" to the other.
#[test]
fn two_harmonic_prodigies_double_each_others_prowess() {
    let s = main_phase()
        .battlefield(P0, &[HARMONIC_PRODIGY, HARMONIC_PRODIGY])
        .hand(P0, &[SHOCK])
        .build();
    let s = resolve_stack(&put(&s, &SHOCK, vec![Target::Player(P1)]));
    let sizes: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Harmonic Prodigy")
        .map(|o| pt(&s, o.id))
        .collect();
    assert_eq!(sizes, vec![(3, 5), (3, 5)]);
}

/// Rule 701.24d: with no permanents of its caster's, it still shuffles, and
/// reveals nothing.
#[test]
fn glimpse_of_tomorrow_with_no_permanents_only_shuffles() {
    let mut orders = std::collections::BTreeSet::new();
    for seed in 0..5 {
        let s = glimpse(
            Scenario::new()
                .seed(seed)
                .library(P0, &[FOREST, SHOCK, HILL_GIANT, SERRA_ANGEL, DIVINATION])
                .battlefield(P1, &[GRIZZLY_BEARS]),
            GameState::clone,
        );
        let s = resolve_top(&s);
        assert_eq!(s.permanents().count(), 1);
        let order: Vec<_> = s
            .player(P0)
            .library
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect();
        assert_eq!(order.len(), 5);
        orders.insert(order);
    }
    assert!(orders.len() > 1, "shuffled");
}

/// Chef's Kiss judges the new targets for the spell's new controller: a
/// "creature you control" now means yours, which it can't choose, so the
/// target is unchanged and illegal (ruling). Nor does it take a spell that
/// targets another spell.
#[test]
fn chefs_kiss_on_a_spell_for_the_opponents_own_creature_does_nothing() {
    let s = main_phase()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, AIR_ELEMENTAL])
        .hand(P0, &[CHEFS_KISS, SHOCK])
        .hand(P1, &[SNAKESKIN_VEIL, COUNTERSPELL])
        .mana(P0, ManaType::Red, 4)
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = kissed(&s, &SNAKESKIN_VEIL, vec![obj(bears)], 3);
    assert_eq!(aimed(&t, "Snakeskin Veil"), vec![vec![obj(bears)]; 2]);
    let t = resolve_stack(&t);
    for id in [bears, bf(&t, P1, &AIR_ELEMENTAL), bf(&t, P0, &HILL_GIANT)] {
        assert_eq!(plus_counters(&t, id), 0);
    }

    let s = put(&s, &SHOCK, vec![Target::Player(P1)]);
    let shock = obj(s.stack[0].source_object());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &COUNTERSPELL, vec![shock], Payment::from_pool());
    let counterspell = obj(s.stack.last().unwrap().source_object());
    assert_ne!(counterspell, shock);
    let s = act(&s, GameAction::pass(P1));
    let kiss = |on| try_cast(&s, P0, &CHEFS_KISS, vec![on], Payment::from_pool());
    assert!(kiss(counterspell).is_err(), "it targets a spell");
    assert!(kiss(shock).is_ok());
}
