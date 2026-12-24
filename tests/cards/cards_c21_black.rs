//! Commander 2021 (C21): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Author of Shadows -------------------------------------------------------------------

/// Author of Shadows: exiles only opponents' graveyards, a nonland card
/// among them is chosen, and that one can be cast with mana of any color
/// for as long as it's exiled.
#[test]
fn author_of_shadows_casts_the_chosen_card_with_any_mana() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[AUTHOR_OF_SHADOWS])
            .graveyard(P0, &[SHOCK])
            .graveyard(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT, FOREST]),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &AUTHOR_OF_SHADOWS, vec![]));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1, "your own stays");
    let (bears, bolt, forest) = (
        exiled(&s, &GRIZZLY_BEARS),
        exiled(&s, &LIGHTNING_BOLT),
        exiled(&s, &FOREST),
    );
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChooseObjects { .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let land = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![forest],
        },
        &ApplyFlags::NONE,
    );
    assert!(land.is_err(), "a nonland card");
    let s = choose(&s, P0, vec![bears]);
    // Next turn, with black mana alone.
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .battlefield(P0, &[SWAMP, SWAMP])
        .add_to(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let to_player = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, bolt, to_player, Payment::tap(&swamps[..1])).is_err());
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::tap(&swamps)).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// With no nonland card there, nothing is chosen, and the graveyard is
/// still exiled.
#[test]
fn author_of_shadows_with_only_lands_to_exile() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[AUTHOR_OF_SHADOWS])
            .graveyard(P1, &[FOREST]),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &AUTHOR_OF_SHADOWS, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.exile.len(), 1);
}

// ----- Blight Mound ------------------------------------------------------------------------

/// Blight Mound: a nontoken creature of yours dying makes a Pest; a Pest
/// token dying makes none, only its own 1 life.
#[test]
fn blight_mound_makes_a_pest_for_each_nontoken_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[BLIGHT_MOUND, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let bolt = |s: &GameState, at: ObjectId| {
        resolve_stack(&play(s, P0, &LIGHTNING_BOLT, vec![Target::Object(at)]))
    };
    let s = bolt(&s, bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.find_on_battlefield_named(P0, "Pest Token"), None);
    let s = bolt(&s, bf(&s, P0, &BEAR_CUB));
    let pest = s.find_on_battlefield_named(P0, "Pest Token").unwrap();
    assert_eq!(pt(&s, pest), (1, 1));
    assert!(!s.has_keyword(pest, Keyword::Menace), "not attacking");
    let s = bolt(&s, pest);
    assert_eq!(s.find_on_battlefield_named(P0, "Pest Token"), None);
    assert_eq!(s.player(P0).life, 21);
}

/// Attacking Pests you control get +1/+0 and have menace; other attackers
/// don't.
#[test]
fn blight_mound_helps_attacking_pests() {
    let pest = CardDefinition::creature(
        OracleId::new("test-pest"),
        "Test Pest",
        "{1}",
        &["Pest"],
        1,
        1,
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLIGHT_MOUND, BEAR_CUB])
        .permanent(P0, pest)
        .build();
    let (pest, bear) = (
        s.find_on_battlefield_named(P0, "Test Pest").unwrap(),
        bf(&s, P0, &BEAR_CUB),
    );
    assert_eq!(pt(&s, pest), (1, 1));
    let s = attack(&s, P0, &[pest, bear], P1);
    assert_eq!(pt(&s, pest), (2, 1));
    assert!(s.has_keyword(pest, Keyword::Menace));
    assert_eq!(pt(&s, bear), (2, 2));
    assert!(!s.has_keyword(bear, Keyword::Menace));
}

// ----- Essence Pulse -----------------------------------------------------------------------

/// Essence Pulse: X is all the life gained this turn, the 2 just gained
/// included, whatever was lost (the ruling); every creature, yours too, and
/// none that arrives later (611.2c).
#[test]
fn essence_pulse_counts_all_life_gained_this_turn() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(
                P0,
                &[
                    ESSENCE_PULSE,
                    LIGHTNING_HELIX,
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                ],
            ),
        P0,
    )
    .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let alone = play(&s, P0, &ESSENCE_PULSE, vec![]);
    assert_eq!(alone.player(P0).life, 22);
    assert_eq!(pt(&alone, angel), (2, 2));
    assert_eq!(alone.find_on_battlefield(P0, &BEAR_CUB), None);
    let later = play(&alone, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&later, bf(&later, P0, &GRIZZLY_BEARS)), (2, 2));
    // 3 life lost and 3 gained earlier: -5/-5.
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let s = play(&s, P0, &LIGHTNING_HELIX, vec![Target::Player(P1)]);
    let s = play(&s, P0, &ESSENCE_PULSE, vec![]);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.find_on_battlefield(P1, &SERRA_ANGEL), None);
}

// ----- Keen Duelist ------------------------------------------------------------------------

/// Keen Duelist: each loses life equal to the other's card's mana value,
/// and each puts their own card into their hand.
#[test]
fn keen_duelist_trades_mana_values() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[KEEN_DUELIST])
            .library(P0, &[SERRA_ANGEL])
            .library(P1, &[GRIZZLY_BEARS]),
        P0,
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let hand = s.player(P1).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18, "Grizzly Bears");
    assert_eq!(s.player(P1).life, 15, "Serra Angel");
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).hand.len(), hand + 1);
}

/// Not on the opponent's upkeep.
#[test]
fn keen_duelist_waits_for_its_controllers_upkeep() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[KEEN_DUELIST]), P1);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Stinging Study ----------------------------------------------------------------------

/// Stinging Study: outside a Commander game nobody owns a commander (rule
/// 903.3), so X is 0, even with a legendary creature.
#[test]
fn stinging_study_without_a_commander_does_nothing() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA])
            .hand(P0, &[STINGING_STUDY])
            .unknown_library(P0, 3),
        P0,
    )
    .build();
    let s = play(&s, P0, &STINGING_STUDY, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.player(P0).hand.is_empty());
}

// ----- Veinwitch Coven ---------------------------------------------------------------------

/// Veinwitch Coven: whenever you gain life, pay {B} to return the targeted
/// creature card; declining returns nothing, and it's paid once whatever the
/// amount.
#[test]
fn veinwitch_coven_returns_a_creature_card_for_b() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[VEINWITCH_COVEN])
            .graveyard(P0, &[BEAR_CUB, SHOCK])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_HELIX]),
        P0,
    )
    .build();
    assert!(s.has_keyword(bf(&s, P0, &VEINWITCH_COVEN), Keyword::Menace));
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = play(&s, P0, &LIGHTNING_HELIX, vec![Target::Player(P1)]);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(theirs)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "from your graveyard");
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(cub)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let no = pay(&s, P0, None);
    assert!(no.find_in_hand(P0, &BEAR_CUB).is_none());
    let yes = pay(&s, P0, Some(Payment::from_pool()));
    assert!(yes.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(yes.pending.is_none() && yes.stack.is_empty());
}

/// An opponent gaining life doesn't trigger it.
#[test]
fn veinwitch_coven_ignores_an_opponents_life() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[VEINWITCH_COVEN])
            .graveyard(P0, &[BEAR_CUB])
            .hand(P1, &[LIGHTNING_HELIX]),
        P1,
    )
    .build();
    let s = play(&s, P1, &LIGHTNING_HELIX, vec![Target::Player(P0)]);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Bold Plagiarist ----------------------------------------------------------------------

/// Bold Plagiarist: an opponent putting counters on their own creature puts
/// as many of the same kind on it; the opponent's own Plagiarist doesn't
/// trigger on that, nor yours on your counters.
#[test]
fn bold_plagiarist_gets_the_same_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BOLD_PLAGIARIST])
        .battlefield(P1, &[BOLD_PLAGIARIST, BEAR_CUB])
        .hand(P0, &[DRAGONSCALE_BOON, BATTLEGROWTH])
        .mana(P0, ManaType::Green, 5)
        .build();
    let theirs = s.find_on_battlefield(P1, &BOLD_PLAGIARIST).unwrap();
    let mine = s.find_on_battlefield(P0, &BOLD_PLAGIARIST).unwrap();
    let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let cub = Target::Object(s.find_on_battlefield(P1, &BEAR_CUB).unwrap());
    let play = |s: &GameState, card: &OracleId, at: Target| {
        resolve_top(&cast(s, P0, card, vec![at], Payment::from_pool()))
    };
    let t = play(&s, &DRAGONSCALE_BOON, bears);
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    assert!(t.stack.is_empty(), "the opponent put them: {:?}", t.stack);
    assert_eq!((t.power(theirs), t.power(mine)), (Some(4), Some(2)));

    // On a creature another player controls: nothing.
    let t = play(&s, &BATTLEGROWTH, cub);
    assert!(t.stack.is_empty());
}

// ----- Marshland Bloodcaster ----------------------------------------------------------------

/// Marshland Bloodcaster: the next spell may be cast for life equal to its
/// mana value (X being 0), additional costs still paid; cast for its mana
/// cost instead, that chance is gone.
#[test]
fn marshland_bloodcaster_offers_life_for_the_next_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MARSHLAND_BLOODCASTER])
        .hand(P0, &[BOLD_PLAGIARIST, FIREBALL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let caster = s.find_on_battlefield(P0, &MARSHLAND_BLOODCASTER).unwrap();
    let by_life = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let i = ability_index(&s, caster, "Rather than pay");
    let s = activate(&s, P0, caster, i, vec![], Payment::from_pool()).unwrap();
    assert!(try_cast(&s, P0, &BOLD_PLAGIARIST, vec![], by_life()).is_err());
    let s = resolve_top(&s);
    let paid = try_cast(&s, P0, &BOLD_PLAGIARIST, vec![], by_life()).unwrap();
    assert_eq!(paid.player(P0).life, 16);
    let at = || vec![Target::Player(P1)];
    assert!(try_cast(&paid, P0, &LIGHTNING_BOLT, at(), by_life()).is_err());
    let ball = try_cast(&s, P0, &FIREBALL, at(), by_life()).unwrap();
    assert_eq!(ball.player(P0).life, 19);

    let bolt = cast(&s, P0, &LIGHTNING_BOLT, at(), Payment::from_pool());
    assert_eq!(bolt.player(P0).life, 20);
    assert!(try_cast(&bolt, P0, &BOLD_PLAGIARIST, vec![], by_life()).is_err());
}

/// Stinging Study: were every card a commander, the mana value of one of
/// yours on the battlefield or in the command zone, of your choice.
#[test]
fn stinging_study_counts_a_commander_in_the_command_zone() {
    let s = plenty(Scenario::new(), P0)
        .card_in_hand(P0, with_commanders(&STINGING_STUDY))
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA])
        .command_zone(P0, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 9)
        .build();
    let s = play(&s, P0, &STINGING_STUDY, vec![]);
    let choosing = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    let buried = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(apply(&s, choosing(buried), &ApplyFlags::NONE).is_err());
    let drawn = |id| {
        let s = apply(&s, choosing(id), &ApplyFlags::NONE).unwrap();
        (s.player(P0).hand.len(), s.player(P0).life)
    };
    assert_eq!(drawn(bf(&s, P0, &ISAMARU_HOUND_OF_KONDA)), (1, 19));
    assert_eq!(drawn(s.command[0]), (4, 16));
}
