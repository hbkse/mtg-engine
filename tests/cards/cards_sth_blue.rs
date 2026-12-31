//! Behaviour tests for the blue Stronghold (STH) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Rebound: a spell that targets a creature can't be chosen, and the new
/// target is a player though the spell could target a creature.
#[test]
fn rebound_sends_a_spell_to_another_player() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[REBOUND])
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let respond = |t| {
        let s = cast(&s, P1, &LIGHTNING_BOLT, vec![t], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let bolt = vec![Target::Object(s.stack[0].source_object())];
        try_cast(&s, P0, &REBOUND, bolt, Payment::from_pool())
    };
    assert!(respond(bears).is_err());
    let s = resolve_top(&respond(Target::Player(P0)).unwrap());
    let to = |t| GameAction::ChooseTargets {
        player: P0,
        targets: vec![t],
    };
    assert!(apply(&s, to(bears), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, to(Target::Player(P1))));
    assert_eq!(s.player(P1).life, 17);
}

/// Silver Wyvern: an ability that targets only it is redirected too.
#[test]
fn silver_wyvern_redirects_an_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .battlefield(P0, &[SILVER_WYVERN])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let wyvern = s.find_on_battlefield(P0, &SILVER_WYVERN).unwrap();
    let tim = s.find_on_battlefield(P1, &PRODIGAL_SORCERER).unwrap();
    let ping = |t| {
        let s = activate(&s, P1, tim, 0, vec![t], Payment::default()).unwrap();
        let s = act(&s, GameAction::pass(P1));
        let ability = Target::Object(s.stack[0].ability_id.unwrap());
        let i = ability_index(&s, wyvern, "Change the target");
        activate(&s, P0, wyvern, i, vec![ability], Payment::from_pool())
    };
    assert!(ping(Target::Player(P0)).is_err());
    let s = resolve_top(&ping(Target::Object(wyvern)).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(tim)]));
    assert!(s.find_in_graveyard(P1, &PRODIGAL_SORCERER).is_some());
}

#[test]
fn dream_halls_casts_a_spell_for_a_card_sharing_a_color() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DREAM_HALLS])
        .hand(P1, &[HILL_GIANT, SHOCK, GRIZZLY_BEARS, ORNITHOPTER, FOREST])
        .build();
    let hand = |c: &OracleId| s.find_in_hand(P1, c).unwrap();
    let with = |spell: &OracleId, discard: &OracleId| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Allowed),
            additional: vec![AdditionalCost::Discard(hand(discard))],
            ..Payment::default()
        };
        try_cast(&s, P1, spell, vec![], payment)
    };
    // The opponent of its controller, too.
    let cast = with(&HILL_GIANT, &SHOCK).unwrap();
    assert_eq!(cast.player(P1).graveyard.len(), 1);
    assert!(
        resolve_top(&cast)
            .find_on_battlefield(P1, &HILL_GIANT)
            .is_some()
    );
    assert!(with(&HILL_GIANT, &GRIZZLY_BEARS).is_err());
    assert!(with(&HILL_GIANT, &FOREST).is_err());
    // A colorless spell shares no color with anything, nor does the spell
    // pay for itself.
    assert!(with(&ORNITHOPTER, &SHOCK).is_err());
    assert!(with(&HILL_GIANT, &HILL_GIANT).is_err());
    assert!(queries::can_cast(&s, hand(&HILL_GIANT), false, None));
    assert!(!queries::can_cast(&s, hand(&GRIZZLY_BEARS), false, None));
}

#[test]
fn dream_halls_replaces_only_the_mana_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_HALLS])
        .hand(P0, &[EVERMIND, CONSUMING_VORTEX, BLAZE, SHOCK, GLACIAL_RAY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let h = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let with = |spell: &OracleId, discard: &OracleId, targets, splice: Vec<ObjectId>| {
        let mut additional = vec![AdditionalCost::Discard(h(discard))];
        additional.extend(splice.into_iter().map(AdditionalCost::Splice));
        let payment = Payment {
            alternative: Some(AlternativeCost::Allowed),
            additional,
            ..Payment::from_pool()
        };
        try_cast(&s, P0, spell, targets, payment)
    };
    let e = with(&EVERMIND, &CONSUMING_VORTEX, vec![], vec![]).unwrap();
    assert_eq!(resolve_top(&e).player(P0).hand.len(), 4);
    assert!(queries::can_cast(&s, h(&EVERMIND), false, None));
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let v = with(
        &CONSUMING_VORTEX,
        &EVERMIND,
        vec![bears, Target::Player(P1)],
        vec![h(&GLACIAL_RAY)],
    )
    .unwrap();
    assert_eq!(resolve_top(&v).player(P1).life, 18);
    // X is 0.
    let card = h(&BLAZE);
    let blaze = |x| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(x)
                .targets(vec![Target::Player(P1)])
                .payment(Payment {
                    alternative: Some(AlternativeCost::Allowed),
                    additional: vec![AdditionalCost::Discard(h(&SHOCK))],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blaze(1).is_err());
    assert!(blaze(0).is_ok());
}

/// Volrath's Shapeshifter: discarding a creature card makes it that card,
/// still able to discard; another card on top makes it itself again.
#[test]
fn volraths_shapeshifter_is_the_creature_card_on_top_of_your_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VOLRATHS_SHAPESHIFTER])
        .hand(P0, &[SERRA_ANGEL, SHOCK])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let it = s.battlefield[0];
    let discard = |s: &GameState, c: &OracleId| {
        let i = ability_index(s, it, "Discard a card");
        let s = resolve_top(&activate(s, P0, it, i, vec![], Payment::from_pool()).unwrap());
        match s.pending {
            Some(_) => choose(&s, P0, vec![s.find_in_hand(P0, c).unwrap()]),
            None => s,
        }
    };
    assert_eq!(s.power(it), Some(0));
    let s = discard(&s, &SERRA_ANGEL);
    let c = s.characteristics(it).unwrap();
    assert_eq!((c.name.as_str(), c.power), ("Serra Angel", Some(4)));
    assert!(s.has_keyword(it, Keyword::Flying));
    let s = discard(&s, &SHOCK);
    assert_eq!(
        s.characteristics(it).unwrap().name,
        "Volrath's Shapeshifter"
    );
    assert_eq!((s.power(it), s.toughness(it)), (Some(0), Some(1)));
}

/// Contempt: the creature and the Aura go to their owners' hands at end of
/// combat, each if it's still there.
#[test]
fn contempt_returns_an_attacker_and_itself() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P1, &CONTEMPT, P0, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &CONTEMPT).is_some());
}

/// Reins of Power: everyone's creatures untap, change sides and have haste,
/// until end of turn.
#[test]
fn reins_of_power_swaps_the_armies_for_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REINS_OF_POWER])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let on = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &REINS_OF_POWER, on, Payment::from_pool()));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    for id in [bears, giant] {
        assert!(!s.object(id).unwrap().tapped && s.has_keyword(id, Keyword::Haste));
    }
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// Mask of the Mimic: a card with the target's name, straight onto the
/// battlefield; finding none is allowed.
#[test]
fn mask_of_the_mimic_finds_a_creatures_double() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MASK_OF_THE_MIMIC])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[SHOCK, HILL_GIANT])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(elves)],
        ..Payment::from_pool()
    };
    let on = vec![Target::Object(giant)];
    let s = resolve_top(&cast(&s, P0, &MASK_OF_THE_MIMIC, on, payment));
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let pick = |ids| GameAction::ChooseObjects {
        player: P0,
        objects: ids,
    };
    assert!(apply(&s, pick(vec![shock]), &ApplyFlags::NONE).is_err());
    let found = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    assert!(
        choose(&s, P0, vec![])
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_none()
    );
    let s = choose(&s, P0, vec![found]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Hesitation counters the first spell anyone casts, once.
#[test]
fn hesitation_counters_a_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[HESITATION])
        .hand(P0, &[HILL_GIANT])
        .build();
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.battlefield.is_empty());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Walking Dream doesn't untap while an opponent has two creatures.
#[test]
fn walking_dream_stays_tapped_against_two_creatures() {
    for (theirs, untaps) in [(1, true), (2, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .turn(2)
            .battlefield_tapped(P0, &[WALKING_DREAM])
            .battlefield(P1, &vec![HILL_GIANT; theirs])
            .unknown_library(P0, 3)
            .build();
        let it = s.find_on_battlefield(P0, &WALKING_DREAM).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Draw
        });
        assert_eq!(!s.object(it).unwrap().tapped, untaps);
    }
}

/// Volrath's Shapeshifter with Ashaya on top of its controller's graveyard
/// is Ashaya: what they control is affected by the text it has (613.6).
#[test]
fn volraths_shapeshifter_with_ashayas_text() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLRATHS_SHAPESHIFTER, GRIZZLY_BEARS])
        .graveyard(P0, &[ASHAYA_SOUL_OF_THE_WILD])
        .build();
    let bear = s.characteristics_arc(bf(&s, P0, &GRIZZLY_BEARS)).unwrap();
    assert!(bear.is_land() && bear.has_subtype("Forest"));
}
