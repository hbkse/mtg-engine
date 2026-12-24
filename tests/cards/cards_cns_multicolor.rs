//! Behaviour tests for the multicolored cards of Conspiracy (CNS): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The permanents `player` controls with this name, a token's without its
/// "Token" (rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|&id| {
            let its = s.characteristics(id).unwrap().name.clone();
            its.strip_suffix(" Token").unwrap_or(&its) == name
        })
        .collect()
}

fn controller(s: &GameState, id: ObjectId) -> PlayerId {
    s.object(id).unwrap().controller
}

/// Brago dealt combat damage to P1, its trigger's targets asked for.
fn brago_connects() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BRAGO_KING_ETERNAL, SOL_RING, HILL_GIANT, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .build();
    let brago = bf(&s, P0, &BRAGO_KING_ETERNAL);
    let s = attack(&to_declare_attackers(&s), P0, &[brago], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

/// Brago: any number of target nonland permanents you control, Brago
/// included, are exiled and return as new objects.
#[test]
fn brago_flickers_any_number_of_your_nonland_permanents() {
    let s = brago_connects();
    let brago = bf(&s, P0, &BRAGO_KING_ETERNAL);
    let giant = bf(&s, P0, &HILL_GIANT);
    let ring = bf(&s, P0, &SOL_RING);
    let refused = |id| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(id)],
        };
        apply(&s, action, &ApplyFlags::NONE).is_err()
    };
    assert!(refused(bf(&s, P0, &FOREST)), "a land");
    assert!(refused(bf(&s, P1, &GRIZZLY_BEARS)), "the opponent's");
    let back = resolve_top(&choose_targets(&s, P0, vec![obj(brago), obj(giant)]));
    assert_ne!(bf(&back, P0, &BRAGO_KING_ETERNAL), brago);
    let new = bf(&back, P0, &HILL_GIANT);
    assert_ne!(new, giant);
    assert_eq!(plus(&back, new), 0);
    assert_eq!(bf(&back, P0, &SOL_RING), ring, "not targeted");
    // None at all.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(bf(&none, P0, &HILL_GIANT), giant);
}

/// Ruling: a permanent you control but another player owns returns under its
/// owner's control.
#[test]
fn brago_returns_a_stolen_permanent_to_its_owner() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAGO_KING_ETERNAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &CONTROL_MAGIC, P1, &GRIZZLY_BEARS)
        .build();
    let brago = bf(&s, P0, &BRAGO_KING_ETERNAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[brago], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Dack Fayden +1: the target player draws two, then discards two.
#[test]
fn dack_plus_one_target_player_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[DACK_FAYDEN])
        .hand(P1, &[FOREST])
        .library(P1, &[SHOCK, HILL_GIANT, PLAINS])
        .build();
    let s = use_ability(&s, P0, &DACK_FAYDEN, "+1", vec![Target::Player(P1)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 3);
    let discard = [&FOREST, &SHOCK].map(|c| s.find_in_hand(P1, c).unwrap());
    let s = choose(&s, P1, discard.to_vec());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    let dack = bf(&s, P0, &DACK_FAYDEN);
    assert_eq!(s.object(dack).unwrap().counter(&CounterKind::Loyalty), 4);
}

/// Dack −2: control of the artifact, even once Dack is gone.
#[test]
fn dack_minus_two_steals_an_artifact_for_good() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DACK_FAYDEN])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(use_ability(&s, P0, &DACK_FAYDEN, "−2", vec![obj(bears)]).is_err());
    let s = resolve_top(&use_ability(&s, P0, &DACK_FAYDEN, "−2", vec![obj(ring)]).unwrap());
    assert_eq!(controller(&s, ring), P0);
    let dack = bf(&s, P0, &DACK_FAYDEN);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(dack)]);
    assert!(s.find_on_battlefield(P0, &DACK_FAYDEN).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(controller(&s, ring), P0);
}

/// Dack −6: the emblem takes every permanent your spell targets, before the
/// spell resolves; one that targets none doesn't trigger it.
#[test]
fn dacks_emblem_takes_the_targeted_permanents() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DACK_FAYDEN])
        .counters(P0, &DACK_FAYDEN, CounterKind::Loyalty, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GIANT_GROWTH, LIGHTNING_BOLT])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &DACK_FAYDEN, "−6", vec![]).unwrap());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let face = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(face.stack.len(), 1, "no permanent targeted");
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![obj(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let taken = resolve_top(&s);
    assert_eq!(controller(&taken, bears), P0);
    assert_eq!(taken.stack.len(), 1, "Giant Growth is still to resolve");
    assert_eq!(controller(&taken, bf(&taken, P1, &HILL_GIANT)), P1);
    // The spell countered in response, its targets are still "those
    // permanents".
    let growth = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let counter = s.find_in_hand(P1, &COUNTERSPELL).unwrap();
    let s = cast_from(&s, P1, counter, vec![obj(growth)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    let s = resolve_top(&s);
    assert_eq!(controller(&s, bears), P0);
}

/// Deathreap Ritual: at each end step, if a creature died this turn, you
/// may draw one card.
#[test]
fn deathreap_ritual_draws_when_a_creature_died() {
    let position = |died, active| {
        let s = Scenario::new()
            .turn(2)
            .active_player(active)
            .battlefield(P0, &[DEATHREAP_RITUAL])
            .creatures_died_this_turn(if died { 2 } else { 0 })
            .unknown_library(P0, 3)
            .build();
        advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some())
    };
    for active in [P0, P1] {
        assert!(position(false, active).stack.is_empty());
        let s = position(true, active);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        assert_eq!(option(&s, P0, 1).player(P0).hand.len(), 1);
        assert_eq!(option(&s, P0, 0).player(P0).hand.len(), 0);
    }
}

/// Extract from Darkness: each player mills two, then you put a creature
/// card from any graveyard, one just milled included, onto the battlefield
/// under your control.
#[test]
fn extract_from_darkness_takes_a_creature_from_any_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EXTRACT_FROM_DARKNESS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, SHOCK, FOREST])
        .library(P1, &[HILL_GIANT, SHOCK, FOREST])
        .build();
    let s = play(&s, P0, &EXTRACT_FROM_DARKNESS, vec![]);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let not_a_creature = GameAction::ChooseObjects {
        player: P0,
        objects: vec![shock],
    };
    assert!(apply(&s, not_a_creature, &ApplyFlags::NONE).is_err());
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Ruling: with no creature card in a graveyard it just finishes.
#[test]
fn extract_from_darkness_with_no_creature_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EXTRACT_FROM_DARKNESS])
        .library(P0, &[FOREST, SHOCK])
        .library(P1, &[SHOCK, FOREST])
        .build();
    let s = play(&s, P0, &EXTRACT_FROM_DARKNESS, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Flamewright: makes a 1/1 Construct with defender; sacrificing a creature
/// with defender deals 1 damage.
#[test]
fn flamewright_makes_and_sacrifices_defenders() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FLAMEWRIGHT, GRIZZLY_BEARS, WALL_OF_STONE])
        .build();
    let made = resolve_top(&use_ability(&s, P0, &FLAMEWRIGHT, "Create a 1/1", vec![]).unwrap());
    let construct = all_named(&made, P0, "Construct")[0];
    assert_eq!(pt(&made, construct), (1, 1));
    assert!(made.has_keyword(construct, Keyword::Defender));
    let c = made.characteristics(construct).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.colors.is_empty());

    let wright = bf(&s, P0, &FLAMEWRIGHT);
    let i = ability_index(&s, wright, "Sacrifice a creature");
    let shoot = |id| {
        let target = vec![Target::Player(P1)];
        activate(&s, P0, wright, i, target, sacrificing(id))
    };
    assert!(shoot(bf(&s, P0, &GRIZZLY_BEARS)).is_err(), "no defender");
    let s = resolve_top(&shoot(bf(&s, P0, &WALL_OF_STONE)).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard(P0, &WALL_OF_STONE).is_some());
}

/// Grenzo enters with X counters; the bottom card of the library enters if
/// it's a creature card whose power isn't greater than his.
#[test]
fn grenzo_puts_small_creatures_from_the_bottom_onto_the_battlefield() {
    for (x, bottom, enters) in [
        (0, GRIZZLY_BEARS, true),
        (0, HILL_GIANT, false),
        (1, HILL_GIANT, true),
        (3, SHOCK, false),
    ] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[GRENZO_DUNGEON_WARDEN])
            .library(P0, &[SAVANNAH_LIONS, bottom.clone()])
            .build();
        let card = s.find_in_hand(P0, &GRENZO_DUNGEON_WARDEN).unwrap();
        let s = resolve_top(&act(
            &s,
            GameAction::cast(P0, card)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
        ));
        assert_eq!(plus(&s, bf(&s, P0, &GRENZO_DUNGEON_WARDEN)), x);
        let s = use_ability(&s, P0, &GRENZO_DUNGEON_WARDEN, "bottom card", vec![]).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.find_on_battlefield(P0, &bottom).is_some(), enters);
        assert_eq!(s.find_in_graveyard(P0, &bottom).is_some(), !enters);
        assert_eq!(s.player(P0).library.len(), 1);
    }
}

/// Ruling: with Grenzo gone, his power as it last existed counts.
#[test]
fn grenzo_gone_compares_his_last_known_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRENZO_DUNGEON_WARDEN])
        .counters(P0, &GRENZO_DUNGEON_WARDEN, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[HILL_GIANT])
        .build();
    let grenzo = bf(&s, P0, &GRENZO_DUNGEON_WARDEN);
    let s = use_ability(&s, P0, &GRENZO_DUNGEON_WARDEN, "bottom card", vec![]).unwrap();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(grenzo)]);
    assert!(s.find_in_graveyard(P0, &GRENZO_DUNGEON_WARDEN).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Ruling: a card exiled instead (Leyline of the Void) enters from exile.
#[test]
fn grenzo_finds_the_card_in_exile() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRENZO_DUNGEON_WARDEN])
        .battlefield(P1, &[LEYLINE_OF_THE_VOID])
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let s = use_ability(&s, P0, &GRENZO_DUNGEON_WARDEN, "bottom card", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Selvala, Explorer Returned: {G} and 1 life for each nonland card
/// revealed, then each player draws. Ruling: not a mana ability; it uses
/// the stack.
#[test]
fn selvala_explorer_returned_adds_mana_and_life() {
    for (theirs, n) in [(SHOCK, 2), (FOREST, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[SELVALA_EXPLORER_RETURNED])
            .library(P0, &[HILL_GIANT])
            .library(P1, &[theirs])
            .build();
        let s = use_ability(&s, P0, &SELVALA_EXPLORER_RETURNED, "Parley", vec![]).unwrap();
        assert_eq!(s.stack.len(), 1, "it can be responded to");
        assert_eq!(s.player(P0).mana_pool.total(), 0);
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).mana_pool.total(), n);
        assert_eq!(s.player(P0).life, 20 + n as i32);
        assert_eq!(s.player(P1).life, 20);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P1).hand.len(), 1);
    }
}

/// Woodvine Elemental: each attacking creature you control gets +1/+1 for
/// each nonland card revealed.
#[test]
fn woodvine_elemental_pumps_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODVINE_ELEMENTAL, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[SHOCK])
        .library(P1, &[HILL_GIANT])
        .build();
    let [elemental, bears, giant] =
        [&WOODVINE_ELEMENTAL, &GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
    let s = attack(&to_declare_attackers(&s), P0, &[elemental, bears], P1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, elemental), (6, 6));
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(pt(&s, giant), (3, 3), "not attacking");
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(pt(&s, bears), (4, 4));
}

/// Dack's Duplicate: a copy of any creature, with haste and dethrone; or a
/// 0/0 that dies.
#[test]
fn dacks_duplicate_copies_with_haste_and_dethrone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DACKS_DUPLICATE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let entering = play(&s, P0, &DACKS_DUPLICATE, vec![]);
    let s = choose(&entering, P0, vec![giant]);
    let copy = all_named(&s, P0, "Hill Giant")[0];
    let s = to_declare_attackers(&s);
    let s = resolve_top(&attack(&s, P0, &[copy], P1));
    assert_eq!(pt(&s, copy), (4, 4));

    let s = choose(&entering, P0, vec![]);
    assert!(s.find_in_graveyard(P0, &DACKS_DUPLICATE).is_some());
}

/// Marchesa, the Black Rose: others of yours have dethrone, and one of yours
/// that dies with a +1/+1 counter comes back at the next end step, under her
/// controller's control.
#[test]
fn marchesa_the_black_rose_brings_back_what_had_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[MARCHESA_THE_BLACK_ROSE, GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN],
        )
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(giant)]);
    assert!(s.stack.is_empty(), "no counter on it");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus(&s, bears), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![obj(bears)], mountain).unwrap());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = through_end_step(&s);
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(plus(&s, back), 0);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Marchesa's Smuggler: a creature gains haste and can't be blocked.
#[test]
fn marchesas_smuggler_slips_a_creature_past() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MARCHESAS_SMUGGLER])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = use_ability(
        &s,
        P0,
        &MARCHESAS_SMUGGLER,
        "can't be blocked",
        vec![obj(bears)],
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = to_declare_attackers(&s);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

/// Magister of Worth: every graveyard's creatures return under their owners'
/// control if grace gets more votes; else all other creatures are destroyed.
#[test]
fn magister_of_worth_forgives_or_condemns() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MAGISTER_OF_WORTH])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&play(&s, P0, &MAGISTER_OF_WORTH, vec![]));
    let grace = option(&option(&s, P0, 0), P1, 0);
    assert!(grace.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(grace.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(grace.find_in_graveyard(P0, &SOL_RING).is_some());
    let condemned = option(&option(&s, P0, 0), P1, 1);
    assert!(condemned.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(
        condemned
            .find_on_battlefield(P0, &MAGISTER_OF_WORTH)
            .is_some()
    );
}
