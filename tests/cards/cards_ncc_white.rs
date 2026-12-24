//! New Capenna Commander, white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Aerial Extortionist: the exiled permanent's owner, and nobody else, may
/// cast it from exile for its cost; that spell draws Extortionist's
/// controller a card.
#[test]
fn aerial_extortionist_lets_the_owner_cast_the_exiled_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .hand(P0, &[AERIAL_EXTORTIONIST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let s = play(&s, P0, &AERIAL_EXTORTIONIST, vec![]);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(forest)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err(), "nonland");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let card = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert!(
        cast_from(&s, P1, card, vec![], free()).is_err(),
        "for its cost"
    );
    let hand = s.player(P0).hand.len();
    let s = cast_from(&s, P1, card, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        hand + 1,
        "not cast from their hand"
    );
    let s = resolve_top(&s);
    bf(&s, P1, &GRIZZLY_BEARS);
}

/// Aerial Extortionist: a spell cast from its owner's hand draws nothing,
/// and combat damage to a player triggers the exile again.
#[test]
fn aerial_extortionist_triggers_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[AERIAL_EXTORTIONIST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bird = bf(&s, P0, &AERIAL_EXTORTIONIST);
    let s = attack(&to_declare_attackers(&s), P0, &[bird], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    exiled(&s, &HILL_GIANT);

    let s = Scenario::new()
        .battlefield(P0, &[AERIAL_EXTORTIONIST])
        .hand(P1, &[ORNITHOPTER])
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &ORNITHOPTER, vec![], Payment::default());
    assert_eq!(s.stack.len(), 1, "from hand: no trigger");
}

/// Angelic Sleuth: another permanent of yours that leaves with counters on
/// it investigates; one without counters, or an opponent's, doesn't.
#[test]
fn angelic_sleuth_investigates_for_permanents_that_had_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ANGELIC_SLEUTH, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[MURDER, MURDER, MURDER])
        .build();
    let kill = |s: &GameState, id| resolve_stack(&play(s, P0, &MURDER, vec![Target::Object(id)]));
    let s = kill(&s, bf(&s, P0, &HILL_GIANT));
    let s = kill(&s, bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(named(&s, P0, "Clue Token"), 0);
    let s = kill(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(named(&s, P0, "Clue Token"), 1);
}

/// Bennie Bracks: a card at each end step of a turn you created a token,
/// the opponent's turn included; none without one.
#[test]
fn bennie_bracks_draws_if_you_created_a_token() {
    for active in [P0, P1] {
        for (caster, drawn) in [(P0, 1), (P1, 0)] {
            let s = plenty(plenty(Scenario::new(), P0), P1)
                .active_player(active)
                .battlefield(P0, &[BENNIE_BRACKS_ZOOLOGIST])
                .hand(P0, &[RAISE_THE_ALARM])
                .hand(P1, &[RAISE_THE_ALARM])
                .unknown_library(P0, 5)
                .unknown_library(P1, 5)
                .build();
            let s = if active == caster {
                s
            } else {
                act(&s, GameAction::pass(active))
            };
            let s = play(&s, caster, &RAISE_THE_ALARM, vec![]);
            let hand = s.player(P0).hand.len();
            let s = through_end_step(&s);
            assert_eq!(s.player(P0).hand.len(), hand + drawn);
        }
    }
}

/// Boss's Chauffeur: one counter plus one for each other creature you
/// control, one more for each that enters, and a Citizen for each as it dies.
#[test]
fn bosss_chauffeur_counts_creatures_and_leaves_citizens() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BOSSS_CHAUFFEUR, ORNITHOPTER, MURDER])
        .build();
    let s = play(&s, P0, &BOSSS_CHAUFFEUR, vec![]);
    let chauffeur = bf(&s, P0, &BOSSS_CHAUFFEUR);
    assert_eq!(pt(&s, chauffeur), (3, 3));
    let s = resolve_stack(&play(&s, P0, &ORNITHOPTER, vec![]));
    assert_eq!(pt(&s, chauffeur), (4, 4));
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(chauffeur)]));
    assert_eq!(named(&s, P0, "Citizen Token"), 4);
}

#[test]
fn damning_verdict_spares_creatures_with_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("stun".into()), 1)
        .hand(P0, &[DAMNING_VERDICT])
        .build();
    let s = play(&s, P0, &DAMNING_VERDICT, vec![]);
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P1, &SOL_RING);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Grand Crescendo: X Citizens, which gain indestructible with the rest.
#[test]
fn grand_crescendo_makes_x_indestructible_citizens() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRAND_CRESCENDO])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GRAND_CRESCENDO,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Citizen Token"), 2);
    for o in s.permanents() {
        assert_eq!(
            s.has_keyword(o.id, Keyword::Indestructible),
            o.controller == P0
        );
    }
}

/// Jailbreak: the opponent's card enters under their control; the reflexive
/// trigger then takes up to one permanent card of yours of no greater mana
/// value.
#[test]
fn jailbreak_returns_theirs_then_yours_of_no_greater_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P1, &[HILL_GIANT, LIGHTNING_BOLT])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, SHOCK])
        .hand(P0, &[JAILBREAK])
        .build();
    let theirs = |c: &OracleId| Target::Object(s.find_in_graveyard(P1, c).unwrap());
    let yours = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    let refused = |t| try_cast(&s, P0, &JAILBREAK, vec![t], Payment::from_pool()).is_err();
    assert!(refused(theirs(&LIGHTNING_BOLT)), "not a permanent card");
    assert!(refused(yours(&GRIZZLY_BEARS)), "an opponent's graveyard");
    let s2 = play(&s, P0, &JAILBREAK, vec![theirs(&HILL_GIANT)]);
    bf(&s2, P1, &HILL_GIANT);
    for c in [&SERRA_ANGEL, &SHOCK] {
        let choice = GameAction::ChooseTargets {
            player: P0,
            targets: vec![yours(c)],
        };
        assert!(apply(&s2, choice, &ApplyFlags::NONE).is_err(), "{c}");
    }
    let s2 = resolve_top(&choose_targets(&s2, P0, vec![yours(&GRIZZLY_BEARS)]));
    bf(&s2, P0, &GRIZZLY_BEARS);
}

/// Master of Ceremonies: the opponent chooses, and both players get it.
#[test]
fn master_of_ceremonies_gives_both_players_what_the_opponent_chooses() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[MASTER_OF_CEREMONIES]), P0);
    let s = resolve_top(&s);
    let hands = |s: &GameState| [P0, P1].map(|p| s.player(p).hand.len());
    let before = hands(&s);
    let money = option(&s, P1, 0);
    let friends = option(&s, P1, 1);
    let secrets = option(&s, P1, 2);
    for p in [P0, P1] {
        assert_eq!(named(&money, p, "Treasure Token"), 1);
        assert_eq!(named(&friends, p, "Citizen Token"), 1);
        assert_eq!(named(&secrets, p, "Treasure Token"), 0);
    }
    assert_eq!(hands(&money), before);
    assert_eq!(hands(&secrets), before.map(|n| n + 1));
}

/// Skyboon Evangelist: support 6 leaves itself out; a creature with a
/// counter that attacks an opponent gains flying, one without doesn't.
#[test]
fn skyboon_evangelist_lifts_attackers_with_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SKYBOON_EVANGELIST])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = play(&s, P0, &SKYBOON_EVANGELIST, vec![]);
    let itself = Target::Object(bf(&s, P0, &SKYBOON_EVANGELIST));
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![itself],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    let s = resolve_stack(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.has_keyword(giant, Keyword::Flying));
}

/// Smuggler's Share: a card if the opponent drew two or more cards this
/// turn, a Treasure if two or more lands entered under their control.
#[test]
fn smugglers_share_punishes_drawing_and_ramping() {
    let end = |spells: &[(&OracleId, bool)]| {
        let mut s = plenty(Scenario::new(), P1)
            .active_player(P1)
            .battlefield(P0, &[SMUGGLERS_SHARE])
            .battlefield(P1, &[FOREST])
            .hand(P1, &[ANCESTRAL_RECALL, HARROW, FOREST])
            .library(P1, &[FOREST; 9])
            .unknown_library(P0, 5)
            .build();
        for (spell, on_itself) in spells {
            if **spell == HARROW {
                let forest = bf(&s, P1, &FOREST);
                s = resolve_top(&cast(&s, P1, &HARROW, vec![], sacrificing(forest)));
                let lands = s.player(P1).library[..2].to_vec();
                s = choose(&s, P1, lands);
            } else {
                let who = if *on_itself { P1 } else { P0 };
                s = play(&s, P1, spell, vec![Target::Player(who)]);
            }
        }
        let hand = s.player(P0).hand.len();
        let s = through_end_step(&s);
        (
            s.player(P0).hand.len() - hand,
            named(&s, P0, "Treasure Token"),
        )
    };
    assert_eq!(end(&[]), (0, 0));
    assert_eq!(end(&[(&ANCESTRAL_RECALL, true)]), (1, 0));
    assert_eq!(end(&[(&ANCESTRAL_RECALL, false)]), (0, 0));
    assert_eq!(end(&[(&HARROW, true)]), (0, 1));
    assert_eq!(end(&[(&ANCESTRAL_RECALL, true), (&HARROW, true)]), (1, 1));
}

/// Tenuous Truce: both draw at the enchanted opponent's end step; either
/// player's attack on the other ends it.
#[test]
fn tenuous_truce_draws_until_somebody_attacks() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TENUOUS_TRUCE])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let on = |p| {
        try_cast(
            &s,
            P0,
            &TENUOUS_TRUCE,
            vec![Target::Player(p)],
            Payment::from_pool(),
        )
    };
    assert!(on(P0).is_err(), "enchant opponent");
    let s = resolve_top(&on(P1).unwrap());

    // Your attack.
    let mine = attack(
        &to_declare_attackers(&s),
        P0,
        &[bf(&s, P0, &GRIZZLY_BEARS)],
        P1,
    );
    let mine = resolve_top(&mine);
    assert!(mine.find_in_graveyard(P0, &TENUOUS_TRUCE).is_some());

    // Theirs.
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    bf(&theirs, P0, &TENUOUS_TRUCE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let hit = resolve_top(&attack(&theirs, P1, &[giant], P0));
    assert!(hit.find_in_graveyard(P0, &TENUOUS_TRUCE).is_some());

    // Nobody's: each draws at their end step, and not at yours.
    let quiet = attack(&theirs, P1, &[], P0);
    let end = advance_until(&quiet, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let hands = |s: &GameState| [P0, P1].map(|p| s.player(p).hand.len());
    let before = hands(&end);
    let end = resolve_top(&end);
    assert_eq!(hands(&end), before.map(|n| n + 1));
    bf(&end, P0, &TENUOUS_TRUCE);
}

/// Contractual Safeguard: in your main phase a shield counter first; then a
/// counter of a kind on one creature goes on each other one.
#[test]
fn contractual_safeguard_spreads_a_counter() {
    let play_it = |main: bool| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[CONTRACTUAL_SAFEGUARD]);
        let s = match main {
            true => s.build(),
            false => s.step(Step::End).build(),
        };
        play(&s, P0, &CONTRACTUAL_SAFEGUARD, vec![])
    };
    let count = |s: &GameState, c: &OracleId, k: &CounterKind| {
        let p = if *c == SERRA_ANGEL { P1 } else { P0 };
        s.object(bf(s, p, c)).unwrap().counter(k)
    };
    let plus = CounterKind::PlusOnePlusOne;
    let s = play_it(false);
    assert!(s.pending.is_none(), "one creature with one kind");
    assert_eq!(count(&s, &HILL_GIANT, &plus), 1);
    assert_eq!(count(&s, &GRIZZLY_BEARS, &plus), 1);
    assert_eq!(count(&s, &SERRA_ANGEL, &plus), 0);
    let shield = CounterKind::shield();
    let s = play_it(true);
    let s = choose(&s, P0, vec![bf(&s, P0, &HILL_GIANT)]);
    // Now both have a counter: the Giant's shield is chosen.
    let s = choose(&s, P0, vec![bf(&s, P0, &HILL_GIANT)]);
    assert_eq!(count(&s, &GRIZZLY_BEARS, &shield), 1);
    assert_eq!(count(&s, &HILL_GIANT, &shield), 1);
    assert_eq!(count(&s, &HILL_GIANT, &plus), 0);
}

/// Resourceful Defense: a permanent's counters go on another as it leaves,
/// and any number of them move for {4}{W}.
#[test]
fn resourceful_defense_saves_and_moves_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RESOURCEFUL_DEFENSE, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[MURDER, MURDER])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let dead = play(&s, P0, &MURDER, vec![Target::Object(bears)]);
    let saved = resolve_top(&choose_targets(&dead, P0, vec![Target::Object(giant)]));
    assert_eq!(pt(&saved, giant), (6, 6));
    let plain = play(&s, P0, &MURDER, vec![Target::Object(giant)]);
    assert!(plain.stack.is_empty() && plain.pending.is_none());

    let both = |a, b| vec![Target::Object(a), Target::Object(b)];
    let used = |t| use_ability(&s, P0, &RESOURCEFUL_DEFENSE, "Move any", t);
    assert!(used(both(bears, bears)).is_err());
    let s = resolve_top(&used(both(bears, giant)).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(options.len(), 4, "none to three");
    let two = [(CounterKind::PlusOnePlusOne, 2)];
    let two = options.iter().position(|o| o[..] == two).unwrap();
    let s = option(&s, P0, two);
    assert_eq!((pt(&s, bears), pt(&s, giant)), ((3, 3), (5, 5)));
}
