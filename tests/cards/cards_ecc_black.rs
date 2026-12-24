//! Behaviour tests for the black Lorwyn Eclipsed Commander (ECC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Aberrant Return: "Put one, two, or three target creature cards from
/// graveyards onto the battlefield under your control. Each of them enters
/// with an additional -1/-1 counter on it."
#[test]
fn aberrant_return_takes_up_to_three_from_any_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ABERRANT_RETURN])
        .graveyard(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .graveyard(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let with = |targets: &[ObjectId]| {
        try_cast(
            &s,
            P0,
            &ABERRANT_RETURN,
            targets.iter().map(|t| Target::Object(*t)).collect(),
            Payment::from_pool(),
        )
    };
    assert!(with(&[]).is_err(), "at least one");
    assert!(with(&[angel, angel]).is_err(), "different cards");
    assert!(with(&[bolt]).is_err(), "creature cards only");
    let three = resolve_top(&with(&[angel, giant, bears]).unwrap());
    for (card, size) in [
        (&SERRA_ANGEL, (3, 3)),
        (&HILL_GIANT, (2, 2)),
        (&GRIZZLY_BEARS, (1, 1)),
    ] {
        assert_eq!(pt(&three, bf(&three, P0, card)), size);
    }
    let one = resolve_top(&with(&[giant]).unwrap());
    assert_eq!(pt(&one, bf(&one, P0, &HILL_GIANT)), (2, 2));
    assert!(one.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Sinister Gnarlbark: "At the beginning of your end step, draw a card and
/// blight 1."
#[test]
fn sinister_gnarlbark_draws_and_blights_a_creature_you_choose() {
    let at_end = |others: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[SINISTER_GNARLBARK])
            .battlefield(P0, others)
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 3)
            .build();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        assert_eq!(s.turn.step, Step::End);
        resolve_top(&s)
    };
    let s = at_end(&[SERRA_ANGEL]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let refused = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![giant],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "a creature you control");
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(pt(&s, angel), (3, 3));
    // Alone, it must blight itself.
    let s = at_end(&[]);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bf(&s, P0, &SINISTER_GNARLBARK)), (-1, 3));
}

/// Lamentation: destroys an opponent's creature and gains 3 life; nothing
/// if the target is illegal by then.
#[test]
fn lamentation_destroys_and_gains_life() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[LAMENTATION])
        .hand(P1, &[MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let own = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &LAMENTATION, vec![]);
    let to = |id| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(id)],
    };
    assert!(apply(&s, to(own), &ApplyFlags::NONE).is_err());
    let s = act(&s, to(giant));
    let done = resolve_top(&s);
    assert!(done.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(done.player(P0).life, 23);

    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &MURDER, vec![Target::Object(giant)]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20, "it doesn't resolve");
}

/// Lamentation's encore: at sorcery speed, for {6}{B}{B}, a token whose own
/// ability triggers.
#[test]
fn lamentation_encores() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[LAMENTATION])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let s = activate_from_graveyard(&s, P0, &LAMENTATION, "Encore", Payment::from_pool());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.object(bf(&s, P0, &LAMENTATION)).unwrap().card.is_token);
}

/// Oft-Nabbed Goat: "{1}: Draw a card. Gain control of this creature and put
/// a -1/-1 counter on it. Only your opponents may activate this ability and
/// only as a sorcery."
#[test]
fn oft_nabbed_goat_is_nabbed_by_the_opponent_as_a_sorcery() {
    let on_turn_of = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[OFT_NABBED_GOAT])
            .mana(P0, ManaType::Colorless, 1)
            .mana(P1, ManaType::Colorless, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let nab = |s: &GameState, by: PlayerId, from: PlayerId| {
        let goat = bf(s, from, &OFT_NABBED_GOAT);
        let i = ability_index(s, goat, "Gain control");
        let done = activate(s, by, goat, i, vec![], Payment::from_pool());
        assert_eq!(queries::can_activate(s, by, goat, i), done.is_ok());
        done
    };
    let yours = on_turn_of(P0);
    assert!(nab(&yours, P0, P0).is_err(), "not its controller");
    let passed = act(&yours, GameAction::pass(P0));
    assert!(nab(&passed, P1, P0).is_err(), "not on another's turn");

    let theirs = on_turn_of(P1);
    let s = resolve_top(&nab(&theirs, P1, P0).unwrap());
    let goat = bf(&s, P1, &OFT_NABBED_GOAT);
    assert_eq!(pt(&s, goat), (-1, 4));
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 1));
    // Its owner may take it back on their own turn, and it stays theirs.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.find_on_battlefield(P1, &OFT_NABBED_GOAT).is_some());
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let s = resolve_top(&nab(&s, P0, P1).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &OFT_NABBED_GOAT)), (-2, 3));
}

/// Oft-Nabbed Goat: "when this creature dies, if it had one or more -1/-1
/// counters on it, its owner draws that many cards and each other player
/// loses that much life", whoever controlled it.
#[test]
fn oft_nabbed_goat_pays_its_owner_when_it_dies() {
    let dies = |counters: u32, stolen: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[OFT_NABBED_GOAT])
            .counters(
                P0,
                &OFT_NABBED_GOAT,
                CounterKind::MinusOneMinusOne,
                counters,
            )
            .hand(P0, &[LIGHTNING_BOLT, HARMLESS_OFFERING])
            .mana(P0, ManaType::Red, 4)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let goat = bf(&s, P0, &OFT_NABBED_GOAT);
        let s = if stolen { give_away(&s, P0, goat) } else { s };
        let goat = vec![Target::Object(goat)];
        resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, goat, Payment::from_pool()))
    };
    for stolen in [false, true] {
        let s = dies(3, stolen);
        assert!(s.find_in_graveyard(P0, &OFT_NABBED_GOAT).is_some());
        let s = resolve_top(&s);
        let kept = usize::from(!stolen);
        assert_eq!(s.player(P0).hand.len(), 3 + kept);
        assert!(s.player(P1).hand.is_empty());
        assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    }
    let s = dies(0, false);
    assert!(s.stack.is_empty(), "three damage doesn't kill it");
}

/// Eventide's Shadow: any number of counters of any kinds, from any
/// player's permanents (ruling); that many cards drawn and life lost, none
/// for none.
#[test]
fn eventides_shadow_draws_for_the_counters_removed() {
    let plus = CounterKind::PlusOnePlusOne;
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EVENTIDES_SHADOW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, plus.clone(), 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
        .counters(P1, &SERRA_ANGEL, plus.clone(), 3)
        .unknown_library(P0, 9)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EVENTIDES_SHADOW,
        vec![],
        Payment::from_pool(),
    ));
    // Of `on_theirs` as many as given from the Angel, none of the others.
    let answered = |on_theirs: usize| {
        let mut s = s.clone();
        while let Some(Decision::EffectChoice {
            choice: EffectChoice::RemoveCounters { from, .. },
            ..
        }) = s.pending.clone()
        {
            let n = if from == Target::Object(angel) {
                on_theirs
            } else {
                0
            };
            s = option(&s, P0, n);
        }
        s
    };
    let two = answered(2);
    assert_eq!(two.object(angel).unwrap().counter(&plus), 1);
    assert_eq!(two.player(P0).hand.len(), 2);
    assert_eq!(two.player(P0).life, 18);
    let none = answered(0);
    assert_eq!(none.player(P0).hand.len(), 0);
    assert_eq!(none.player(P0).life, 20);
}

/// Grave Venerations: you become the monarch, and at your end step the
/// monarch may take back a creature card; whoever is the monarch as it
/// resolves counts too (rule 603.4).
#[test]
fn grave_venerations_returns_a_creature_for_the_monarch() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRAVE_VENERATIONS])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &GRAVE_VENERATIONS, vec![]));
    assert_eq!(s.monarch, Some(P0));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::End);
    let aim = |targets| {
        let player = P0;
        apply(
            &s,
            GameAction::ChooseTargets { player, targets },
            &ApplyFlags::NONE,
        )
    };
    let card = |p, id: &OracleId| Target::Object(s.find_in_graveyard(p, id).unwrap());
    assert!(aim(vec![card(P0, &FOREST)]).is_err());
    assert!(aim(vec![card(P1, &HILL_GIANT)]).is_err());
    assert!(aim(vec![]).is_ok(), "up to one");
    let mut s = aim(vec![card(P0, &GRIZZLY_BEARS)]).unwrap();
    let kept = resolve_stack(&s);
    assert!(kept.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    s.monarch = Some(P1);
    let lost = resolve_stack(&s);
    assert!(lost.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Grave Venerations drains for each creature of yours that dies.
#[test]
fn grave_venerations_drains_as_your_creatures_die() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(P0, &[GRAVE_VENERATIONS, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}
