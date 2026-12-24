//! Behaviour tests for the red Marvel Super Heroes Commander (MSC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn red_1_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn red_1_treasures(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Treasure Token")
        .count()
}

/// Casts from P0's hand with the pool, resolves the stack until something
/// is asked.
fn red_1_play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Runs to the beginning of combat on P0's turn with its triggers on the
/// stack, or to the declaration of attackers if there were none.
fn red_1_combat(s: &GameState) -> GameState {
    advance_until(s, |s| {
        (s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty())
            || s.pending.is_some()
            || !matches!(s.turn.step, Step::PrecombatMain | Step::BeginningOfCombat)
    })
}

fn red_1_swing(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_declare_attackers(s), P0, attackers, P1)
}

fn red_1_kicked(times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times }],
        ..Payment::from_pool()
    }
}

fn red_1_exiled_playable(s: &GameState, card: &OracleId, targets: Vec<Target>) -> bool {
    cast_from(s, P0, exiled(s, card), targets, Payment::from_pool()).is_ok()
}

fn red_1_free_cast(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected a free cast, got {other:?}"),
    }
}

/// Abomination: cast from the graveyard for {4}{R} the turn it's discarded,
/// not if it was put there otherwise.
#[test]
fn abomination_world_ravager_has_mayhem() {
    let mayhem = || Payment {
        alternative: Some(AlternativeCost::Mayhem),
        ..Payment::from_pool()
    };
    let s = pool_for(
        Scenario::new()
            .permanent(P0, discarder())
            .hand(P0, &[ABOMINATION_WORLD_RAVAGER]),
        P0,
        "{4}{R}",
    )
    .build();
    let s = discard_for_life(&s, s.find_in_hand(P0, &ABOMINATION_WORLD_RAVAGER).unwrap());
    let card = s.find_in_graveyard(P0, &ABOMINATION_WORLD_RAVAGER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], mayhem()).unwrap());
    let id = bf(&s, P0, &ABOMINATION_WORLD_RAVAGER);
    assert_eq!(pt(&s, id), (10, 10));
    assert!(s.has_keyword(id, Keyword::Menace) && s.has_keyword(id, Keyword::Trample));

    let s = pool_for(
        Scenario::new().graveyard(P0, &[ABOMINATION_WORLD_RAVAGER]),
        P0,
        "{4}{R}",
    )
    .build();
    let card = s.find_in_graveyard(P0, &ABOMINATION_WORLD_RAVAGER).unwrap();
    assert!(cast_from(&s, P0, card, vec![], mayhem()).is_err());
}

/// Alex Wilder: a creature cast from hand gets nothing; escaped, he pumps
/// himself, and another creature cast from the graveyard gets it too.
#[test]
fn alex_wilder_runaway_pumps_what_wasnt_cast_from_hand() {
    let (s, alex) = cast_creature(&ALEX_WILDER_RUNAWAY, "{1}{R}");
    assert_eq!(pt(&s, alex), (1, 3), "cast from hand");
    assert!(!s.has_keyword(alex, Keyword::Haste));

    let escape = |n: usize| {
        let s = pool_for(
            Scenario::new()
                .graveyard(P0, &[ALEX_WILDER_RUNAWAY])
                .graveyard(P0, &vec![FOREST; n]),
            P0,
            "{2}{R}",
        )
        .build();
        let id = s.find_in_graveyard(P0, &ALEX_WILDER_RUNAWAY).unwrap();
        let others = s.player(P0).graveyard.iter().filter(|c| **c != id);
        let payment = Payment {
            alternative: Some(AlternativeCost::Escape),
            additional: others.map(|c| AdditionalCost::Exile(*c)).collect(),
            ..Payment::from_pool()
        };
        cast_from(&s, P0, id, vec![], payment)
    };
    assert!(escape(2).is_err(), "three other cards");
    let s = resolve_top(&escape(3).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let alex = bf(&s, P0, &ALEX_WILDER_RUNAWAY);
    assert_eq!(pt(&s, alex), (3, 3));
    assert!(s.has_keyword(alex, Keyword::Haste));
}

#[test]
fn alex_wilder_runaway_sees_other_creatures() {
    // From hand: no trigger at all (603.4).
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[ALEX_WILDER_RUNAWAY])
            .hand(P0, &[BEAR_CUB]),
        P0,
        "{1}{G}",
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());

    // Put onto the battlefield without being cast: nothing either.
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ALEX_WILDER_RUNAWAY])
            .graveyard(P0, &[BEAR_CUB])
            .hand(P0, &[REANIMATE]),
        P0,
    )
    .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REANIMATE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));

    // Cast from exile (Chase Stein's card).
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ALEX_WILDER_RUNAWAY, CHASE_STEIN_RUNAWAY])
            .hand(P0, &[FOREST])
            .library(P0, &[BEAR_CUB]),
        P0,
    )
    .build();
    let s = red_1_chase(&s);
    let s = cast_from(&s, P0, exiled(&s, &BEAR_CUB), vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (4, 2));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert_eq!(pt(&s, bf(&s, P0, &ALEX_WILDER_RUNAWAY)), (1, 3));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, bear), (2, 2), "until end of turn");
}

/// P0's Chase Stein discards the only card in hand and resolves.
fn red_1_chase(s: &GameState) -> GameState {
    let chase = bf(s, P0, &CHASE_STEIN_RUNAWAY);
    let i = ability_index(s, chase, "Exile the top card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..Payment::default()
    };
    resolve_top(&activate(s, P0, chase, i, vec![], payment).unwrap())
}

/// Alicia Masters: a Treasure at combat only after a noncreature spell.
#[test]
fn alicia_masters_skilled_sculptor_makes_a_treasure_after_a_noncreature_spell() {
    for (card, targets, made) in [
        (LIGHTNING_BOLT, vec![Target::Player(P1)], 1),
        (BEAR_CUB, vec![], 0),
    ] {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, &[ALICIA_MASTERS_SKILLED_SCULPTOR])
                .hand(P0, std::slice::from_ref(&card)),
            P0,
        )
        .build();
        let s = red_1_combat(&red_1_play(&s, &card, targets));
        assert_eq!(s.stack.len(), made);
        assert_eq!(red_1_treasures(&resolve_stack(&s), P0), made);
    }
}

/// ... and everyone gets their creatures back at her controller's end step.
#[test]
fn alicia_masters_skilled_sculptor_returns_creatures_to_their_owners() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ALICIA_MASTERS_SKILLED_SCULPTOR, HILL_GIANT, SOL_RING])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[HARMLESS_OFFERING, HARMLESS_OFFERING, CONTROL_MAGIC]),
        P0,
    )
    .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let ring = bf(&s, P0, &SOL_RING);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = give_away(&s, P0, giant);
    let s = give_away(&s, P0, ring);
    let s = red_1_play(&s, &CONTROL_MAGIC, vec![Target::Object(angel)]);
    assert_eq!(s.object(angel).unwrap().controller, P0);
    let s = through_end_step(&s);
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert_eq!(s.object(angel).unwrap().controller, P1, "a newer effect");
    assert_eq!(s.object(ring).unwrap().controller, P1, "not a creature");
}

/// Asgardian Inspiration: the top card is playable this turn only.
#[test]
fn asgardian_inspiration_exiles_a_card_to_play_this_turn() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[ASGARDIAN_INSPIRATION])
            .library(P0, &[LIGHTNING_BOLT, FOREST])
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let s = red_1_play(&s, &ASGARDIAN_INSPIRATION, vec![]);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(red_1_exiled_playable(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)]
    ));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).is_err());
}

/// ... and comes back for {2} after noncombat damage to an opponent.
#[test]
fn asgardian_inspiration_returns_after_noncombat_damage() {
    let shot = |target: PlayerId| {
        let s = pool_for(
            Scenario::new()
                .graveyard(P0, &[ASGARDIAN_INSPIRATION])
                .hand(P0, &[LIGHTNING_BOLT]),
            P0,
            "{2}{R}",
        )
        .build();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(target)],
            Payment {
                pool: Some(vec![0]),
                ..Payment::from_pool()
            },
        );
        resolve_top(&s)
    };
    let s = shot(P0);
    assert!(s.stack.is_empty() && s.pending.is_none(), "damage to you");
    let s = shot(P1);
    assert_eq!(s.stack.len(), 1);
    let asked = resolve_top(&s);
    let s = pay(&asked, P0, None);
    assert!(s.find_in_graveyard(P0, &ASGARDIAN_INSPIRATION).is_some());
    let s = pay(&asked, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &ASGARDIAN_INSPIRATION).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn asgardian_inspiration_ignores_combat_damage() {
    let s = Scenario::new()
        .graveyard(P0, &[ASGARDIAN_INSPIRATION])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &BEAR_CUB));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.stack.is_empty());
}

/// Batroc: kicked twice he's 4/4 and deals 4 to each of up to two targets.
#[test]
fn batroc_the_leaper_kicks_for_counters_and_damage() {
    let start = || {
        pool_for(
            Scenario::new()
                .hand(P0, &[BATROC_THE_LEAPER])
                .battlefield(P1, &[SERRA_ANGEL]),
            P0,
            "{5}{R}",
        )
        .build()
    };
    let s = start();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &BATROC_THE_LEAPER, vec![], red_1_kicked(2)));
    let batroc = bf(&s, P0, &BATROC_THE_LEAPER);
    assert_eq!(pt(&s, batroc), (4, 4));
    let both = vec![Target::Object(angel), Target::Player(P1)];
    let mut three = both.clone();
    three.push(Target::Object(batroc));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: three
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
    let done = resolve_top(&choose_targets(&s, P0, both));
    assert_eq!(done.player(P1).life, 16);
    assert!(done.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let done = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(done.player(P1).life, 16, "one target");
    assert!(done.find_on_battlefield(P1, &SERRA_ANGEL).is_some());

    // Unkicked: no counters, no targets, no damage.
    let s = red_1_play(&start(), &BATROC_THE_LEAPER, vec![]);
    let s = if s.pending.is_some() {
        let face = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Player(P1)],
        };
        assert!(apply(&s, face, &ApplyFlags::NONE).is_err(), "up to none");
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bf(&s, P0, &BATROC_THE_LEAPER)), (2, 2));
    assert_eq!(s.player(P1).life, 20);
}

/// Big Wheel: discard for a card, or not; crew 2 makes a 4/4 trampler.
#[test]
fn big_wheel_rummages_and_is_crewed() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[BIG_WHEEL, FOREST])
            .library(P0, &[ISLAND, ISLAND])
            .battlefield(P0, &[SAVANNAH_LIONS, SCRYB_SPRITES]),
        P0,
    )
    .build();
    let asked = red_1_play(&s, &BIG_WHEEL, vec![]);
    let forest = asked.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&asked, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "no discard, no card");
    let s = choose(&asked, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());

    let wheel = bf(&s, P0, &BIG_WHEEL);
    assert!(!s.characteristics(wheel).unwrap().is_creature());
    let i = ability_index(&s, wheel, "Crew");
    let crew = |who: &OracleId| activate(&s, P0, wheel, i, vec![], tapping(&[bf(&s, P0, who)]));
    assert!(crew(&SCRYB_SPRITES).is_err(), "power 1");
    let s = resolve_top(&crew(&SAVANNAH_LIONS).unwrap());
    assert_eq!(pt(&s, wheel), (4, 4));
    assert!(s.has_keyword(wheel, Keyword::Trample));
}

/// Bionic Blow: +X/+0, then its new power to up to one other creature.
#[test]
fn bionic_blow_pumps_then_hits_up_to_one_other() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[BIONIC_BLOW])
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
            .battlefield(P1, &[RUNE_SCARRED_DEMON]),
        P0,
        "{4}{R}{R}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let demon = bf(&s, P1, &RUNE_SCARRED_DEMON);
    let blow = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &BIONIC_BLOW).unwrap())
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(4)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .map(|s| resolve_top(&s))
    };
    let t = blow(vec![bear, demon]).unwrap();
    assert_eq!(pt(&t, bear), (6, 2));
    assert!(t.find_in_graveyard(P1, &RUNE_SCARRED_DEMON).is_some());
    let t = blow(vec![bear, giant]).unwrap();
    assert!(t.find_in_graveyard(P0, &HILL_GIANT).is_some(), "your own");
    let t = blow(vec![bear]).unwrap();
    assert_eq!(pt(&t, bear), (6, 2));
    assert_eq!(t.object(demon).unwrap().damage, 0);
    assert!(blow(vec![bear, bear]).is_err(), "another creature");
    assert!(blow(vec![demon, bear]).is_err(), "a creature you control");
}

/// Captain America's Motorcycle: flash; +2/+0 on a creature, or on itself,
/// a Vehicle that isn't a creature yet.
#[test]
fn captain_americas_motorcycle_boosts_a_creature_or_vehicle() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[CAPTAIN_AMERICAS_MOTORCYCLE])
            .battlefield(P0, &[SCRYB_SPRITES])
            .battlefield(P1, &[BEAR_CUB, SOL_RING]),
        P0,
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let s = red_1_play(&s, &CAPTAIN_AMERICAS_MOTORCYCLE, vec![]);
    let cycle = bf(&s, P0, &CAPTAIN_AMERICAS_MOTORCYCLE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let ring = bf(&s, P1, &SOL_RING);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(ring)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let t = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(pt(&t, bear), (4, 2));

    let t = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cycle)]));
    let i = ability_index(&t, cycle, "Crew");
    let t = if t.priority == Some(P1) {
        act(&t, GameAction::pass(P1))
    } else {
        t
    };
    let crew = tapping(&[bf(&t, P0, &SCRYB_SPRITES)]);
    let t = resolve_top(&activate(&t, P0, cycle, i, vec![], crew).unwrap());
    assert_eq!(pt(&t, cycle), (5, 1));
}

/// Chase Stein: tap and discard; the card stays playable until the end of
/// your next turn.
#[test]
fn chase_stein_runaway_exiles_a_card_until_your_next_turn_ends() {
    let s = Scenario::new()
        .battlefield(P0, &[CHASE_STEIN_RUNAWAY, MOUNTAIN])
        .hand(P0, &[FOREST])
        .library(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = red_1_chase(&s);
    assert!(s.object(bf(&s, P0, &CHASE_STEIN_RUNAWAY)).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let mountain = bf(&s, P0, &MOUNTAIN);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let paid = |s: &GameState| {
        cast_from(
            s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
    };
    assert!(paid(&s).is_ok());
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority == Some(P0));
    assert!(paid(&s).is_err());
}

#[test]
fn chase_stein_runaway_needs_a_card_to_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[CHASE_STEIN_RUNAWAY])
        .library(P0, &[LIGHTNING_BOLT])
        .build();
    let chase = bf(&s, P0, &CHASE_STEIN_RUNAWAY);
    let i = ability_index(&s, chase, "Exile the top card");
    assert!(activate(&s, P0, chase, i, vec![], Payment::default()).is_err());
}

#[test]
fn concentrated_fire_deals_five_to_a_creature() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[CONCENTRATED_FIRE])
            .battlefield(P1, &[RUNE_SCARRED_DEMON]),
        P0,
    )
    .build();
    let demon = bf(&s, P1, &RUNE_SCARRED_DEMON);
    let player = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &CONCENTRATED_FIRE, player, Payment::from_pool()).is_err());
    let s = red_1_play(&s, &CONCENTRATED_FIRE, vec![Target::Object(demon)]);
    assert_eq!(s.object(demon).unwrap().damage, 5);
}

/// Contract Hero: a Treasure; attacking, a sacrificed artifact or a
/// discarded card for +2/+0, or neither.
#[test]
fn contract_hero_pays_to_grow_when_it_attacks() {
    let (s, _) = cast_creature(&CONTRACT_HERO, "{2}{R}");
    assert_eq!(red_1_treasures(&s, P0), 1);

    let s = Scenario::new()
        .battlefield(P0, &[CONTRACT_HERO, SOL_RING])
        .hand(P0, &[FOREST])
        .build();
    let hero = bf(&s, P0, &CONTRACT_HERO);
    let ring = bf(&s, P0, &SOL_RING);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&red_1_swing(&s, &[hero]));
    let t = choose(&s, P0, vec![ring]);
    assert_eq!(pt(&t, hero), (4, 3));
    assert!(t.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(t.find_in_hand(P0, &FOREST).is_some());
    let t = choose(&s, P0, vec![forest]);
    assert_eq!(pt(&t, hero), (4, 3));
    assert!(t.find_in_graveyard(P0, &FOREST).is_some());
    let t = choose(&s, P0, vec![]);
    assert_eq!(pt(&t, hero), (2, 3));
}

/// Crossover Collaboration: two cards until the end of your next turn; a
/// Treasure only with teamwork.
#[test]
fn crossover_collaboration_exiles_two_and_pays_teamwork() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[CROSSOVER_COLLABORATION])
            .battlefield(P0, &[BEAR_CUB, SCRYB_SPRITES])
            .library(P0, &[LIGHTNING_BOLT, HEALING_SALVE, FOREST]),
        P0,
    )
    .build();
    let t = red_1_play(&s, &CROSSOVER_COLLABORATION, vec![]);
    assert_eq!(red_1_treasures(&t, P0), 0);
    assert_eq!(exiled_owned_by(&t, P0).len(), 2);
    let bolt = vec![Target::Player(P1)];
    assert!(red_1_exiled_playable(&t, &LIGHTNING_BOLT, bolt));
    let team = |who: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Teamwork(vec![bf(&s, P0, who)])],
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &CROSSOVER_COLLABORATION, vec![], payment)
    };
    assert!(team(&SCRYB_SPRITES).is_err(), "power 1");
    let t = resolve_top(&team(&BEAR_CUB).unwrap());
    assert_eq!(red_1_treasures(&t, P0), 1);
    assert_eq!(exiled_owned_by(&t, P0).len(), 2);
}

/// Daredevil's Billy Club: 2 to any target and 1 to you; +1/+0 and menace.
#[test]
fn daredevils_billy_club_hits_and_equips() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[DAREDEVILS_BILLY_CLUB])
            .battlefield(P0, &[BEAR_CUB]),
        P0,
    )
    .build();
    let s = red_1_play(&s, &DAREDEVILS_BILLY_CLUB, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
    let bear = bf(&s, P0, &BEAR_CUB);
    let on = vec![Target::Object(bear)];
    let s = resolve_top(&use_ability(&s, P0, &DAREDEVILS_BILLY_CLUB, "Equip", on).unwrap());
    assert_eq!(pt(&s, bear), (3, 2));
    assert!(s.has_keyword(bear, Keyword::Menace));
}

/// Daredevil, Fearless Fighter: attacking, he deals the exiled card's mana
/// value to you, and that much to the opponent; the card is playable.
#[test]
fn daredevil_fearless_fighter_shares_the_pain() {
    let run = |top: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[DAREDEVIL_FEARLESS_FIGHTER])
            .library(P0, std::slice::from_ref(top))
            .build();
        let hero = bf(&s, P0, &DAREDEVIL_FEARLESS_FIGHTER);
        resolve_top(&red_1_swing(&s, &[hero]))
    };
    let s = run(&SERRA_ANGEL);
    assert_eq!((s.player(P0).life, s.player(P1).life), (15, 20));
    assert!(s.exile.contains(&exiled(&s, &SERRA_ANGEL)));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (15, 15));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 12);

    // A land has mana value 0: no damage (120.8), and it can be played.
    let s = run(&FOREST);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// ... for any source of yours, not an opponent's.
#[test]
fn daredevil_fearless_fighter_only_counts_your_sources() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[DAREDEVIL_FEARLESS_FIGHTER])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
        "{R}",
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));

    let s = pool_for(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[DAREDEVIL_FEARLESS_FIGHTER])
            .hand(P1, &[LIGHTNING_BOLT]),
        P1,
        "{R}",
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
}

/// Elektra: 2 damage to you, then a reflexive 4 to a creature; or nothing.
#[test]
fn elektra_femme_fatale_trades_blood() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[ELEKTRA_FEMME_FATALE])
            .battlefield(P1, &[SERRA_ANGEL]),
        P0,
    )
    .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let asked = red_1_play(&s, &ELEKTRA_FEMME_FATALE, vec![]);
    let s = option(&asked, P0, 0);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
    let s = option(&asked, P0, 1);
    assert_eq!(s.player(P0).life, 18);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn experimental_armor_lifts_its_wearer() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[EXPERIMENTAL_ARMOR])
            .hand(P0, &[BEAR_CUB]),
        P0,
    )
    .build();
    let s = red_1_play(&s, &BEAR_CUB, vec![]);
    let bear = bf(&s, P0, &BEAR_CUB);
    let on = vec![Target::Object(bear)];
    let s = resolve_top(&use_ability(&s, P0, &EXPERIMENTAL_ARMOR, "Equip", on).unwrap());
    assert_eq!(pt(&s, bear), (3, 3));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let s = red_1_swing(&s, &[bear]);
    assert!(s.object(bear).unwrap().is_attacking(), "haste");
}

/// Extremis Elite: once, two counters and 1 damage; {3} the turn it enters.
#[test]
fn extremis_elite_powers_up_once() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[EXTREMIS_ELITE]),
        P0,
        "{8}{R}{R}",
    )
    .build();
    let elite = bf(&s, P0, &EXTREMIS_ELITE);
    let at = || vec![Target::Player(P1)];
    let s = resolve_top(&use_ability(&s, P0, &EXTREMIS_ELITE, "Power-up", at()).unwrap());
    assert_eq!(pt(&s, elite), (4, 4));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).mana_pool.total(), 5);
    assert!(use_ability(&s, P0, &EXTREMIS_ELITE, "Power-up", at()).is_err());

    // {4}{R} less {1}{R} is {3}.
    let s = pool_for(Scenario::new().hand(P0, &[EXTREMIS_ELITE]), P0, "{4}{R}").build();
    let s = red_1_play(&s, &EXTREMIS_ELITE, vec![]);
    let s = resolve_top(&use_ability(&s, P0, &EXTREMIS_ELITE, "Power-up", at()).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.player(P1).life, 19);
}

/// Firebird: only the other attackers get +X/+0, X her power as it resolves.
#[test]
fn firebird_blazing_ranger_boosts_the_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREBIRD_BLAZING_RANGER, BEAR_CUB, HILL_GIANT])
        .counters(P0, &FIREBIRD_BLAZING_RANGER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let firebird = bf(&s, P0, &FIREBIRD_BLAZING_RANGER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&red_1_swing(&s, &[firebird, bear]));
    assert_eq!(pt(&s, firebird), (2, 4));
    assert_eq!(pt(&s, bear), (4, 2));
    assert_eq!(pt(&s, giant), (3, 3), "not attacking");
}

/// Flame On!: noncreature, nonland cards in your graveyard; rebound from
/// hand, when the card itself is in exile.
#[test]
fn flame_on_counts_your_graveyard_and_rebounds() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FLAME_ON])
            .graveyard(P0, &[LIGHTNING_BOLT, SOL_RING, FOREST, BEAR_CUB, MEMNITE])
            .graveyard(P1, &[LIGHTNING_BOLT])
            .battlefield(P0, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = red_1_play(&s, &FLAME_ON, vec![Target::Object(giant)]);
    assert_eq!(red_1_plus(&s, giant), 2);
    assert!(s.has_keyword(giant, Keyword::Flying));
    let card = exiled(&s, &FLAME_ON);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert!(!s.has_keyword(giant, Keyword::Flying));
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, card, vec![Target::Object(giant)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(red_1_plus(&s, giant), 4);
    assert!(s.find_in_graveyard(P0, &FLAME_ON).is_some());
}

/// Franklin Richards: discover 6 at combat after a noncreature spell.
#[test]
fn franklin_richards_ascendant_discovers_six() {
    let start = |card: &OracleId| {
        plenty(
            Scenario::new()
                .battlefield(P0, &[FRANKLIN_RICHARDS_ASCENDANT])
                .hand(P0, std::slice::from_ref(card))
                .library(
                    P0,
                    &[FOREST, ABOMINATION_WORLD_RAVAGER, SERRA_ANGEL, ISLAND],
                ),
            P0,
        )
        .build()
    };
    let s = red_1_play(
        &start(&LIGHTNING_BOLT),
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
    );
    let s = resolve_top(&red_1_combat(&s));
    let angel = red_1_free_cast(&s);
    assert_eq!(s.object(angel).unwrap().card.name, "Serra Angel");
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(kept.player(P0).library.len(), 3, "the rest on the bottom");
    let s = resolve_stack(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());

    let s = red_1_combat(&red_1_play(&start(&BEAR_CUB), &BEAR_CUB, vec![]));
    assert!(s.stack.is_empty());
}

#[test]
fn furious_strength_boosts_and_gives_menace() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FURIOUS_STRENGTH])
            .battlefield(P0, &[BEAR_CUB]),
        P0,
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = red_1_play(&s, &FURIOUS_STRENGTH, vec![Target::Object(bear)]);
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(s.has_keyword(bear, Keyword::Menace));
}

/// Hawkeye: he counts himself; another Hero deals the damage itself.
#[test]
fn hawkeye_trick_shot_has_each_hero_shoot() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[HAWKEYE_TRICK_SHOT, HULK_BRUCE_BANNER, BEAR_CUB])
            .battlefield(P1, &[HULK_BRUCE_BANNER]),
        P0,
    )
    .build();
    let s = red_1_play(&s, &HAWKEYE_TRICK_SHOT, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19, "only Heroes you control");
    let s = red_1_play(&s, &BEAR_CUB, vec![]);
    assert!(s.pending.is_none(), "not a Hero");
    let s = red_1_play(&s, &HULK_BRUCE_BANNER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
}

/// "It deals damage": a lifelinking Hero's damage gains its controller life.
#[test]
fn hawkeye_trick_shot_damage_comes_from_the_hero_that_entered() {
    let hero = CardDefinition::creature(
        OracleId::new("test-lifelink-hero"),
        "Lifelink Hero",
        "{0}",
        &["Hero"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Lifelink]);
    let s = Scenario::new()
        .battlefield(P0, &[HAWKEYE_TRICK_SHOT])
        .card_in_hand(P0, hero)
        .build();
    let card = s.player(P0).hand[0];
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Heroes for Hire: three Treasures, each a card this turn.
#[test]
fn heroes_for_hire_turns_treasures_into_cards() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[HEROES_FOR_HIRE])
            .battlefield(P0, &[SOL_RING])
            .library(P0, &[FOREST, ISLAND]),
        P0,
        "{3}{R}{R}",
    )
    .build();
    let s = red_1_play(&s, &HEROES_FOR_HIRE, vec![]);
    assert_eq!(red_1_treasures(&s, P0), 3);
    let card = bf(&s, P0, &HEROES_FOR_HIRE);
    let i = ability_index(&s, card, "Sacrifice a Treasure");
    let ring = bf(&s, P0, &SOL_RING);
    assert!(activate(&s, P0, card, i, vec![], sacrificing(ring)).is_err());
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let s = resolve_top(&activate(&s, P0, card, i, vec![], sacrificing(treasure)).unwrap());
    assert_eq!(red_1_treasures(&s, P0), 2);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Hulk, Always Angry: every artifact, yours too; he must attack.
#[test]
fn hulk_always_angry_smashes_artifacts_and_must_attack() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[HULK_ALWAYS_ANGRY])
            .battlefield(P0, &[SOL_RING, BEAR_CUB])
            .battlefield(P1, &[MEMNITE, SERRA_ANGEL]),
        P0,
    )
    .build();
    let s = red_1_play(&s, &HULK_ALWAYS_ANGRY, vec![]);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &MEMNITE).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[HULK_ALWAYS_ANGRY, BEAR_CUB])
        .build();
    let hulk = bf(&s, P0, &HULK_ALWAYS_ANGRY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bear], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[hulk], P1).is_ok());
}

/// Hulkling: a copy but for his name, 4/4, flying and this ability, until
/// end of turn; no target is fine.
#[test]
fn hulkling_young_avenger_copies_another_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[HULKLING_YOUNG_AVENGER])
            .battlefield(P1, &[HILL_GIANT, GIANT_SPIDER])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, BEAR_CUB])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let hulkling = bf(&s, P0, &HULKLING_YOUNG_AVENGER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let bolt = |s: &GameState| {
        let at = vec![Target::Player(P1)];
        cast(s, P0, &LIGHTNING_BOLT, at, Payment::from_pool())
    };
    let s = bolt(&s);
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(hulkling)],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err(), "other");
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(
        none.characteristics(hulkling)
            .unwrap()
            .has_subtype("Skrull")
    );

    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let c = s.characteristics(hulkling).unwrap();
    assert_eq!(c.name, "Hulkling, Young Avenger");
    assert!(c.has_subtype("Giant") && !c.has_subtype("Hero"));
    assert!(!c.is_legendary(), "Hill Giant isn't");
    assert_eq!(pt(&s, hulkling), (4, 4));
    assert!(s.has_keyword(hulkling, Keyword::Flying));

    // A creature spell doesn't trigger it; the copy still has the ability.
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(s.pending.is_none());
    let s = bolt(&resolve_stack(&s));
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(spider)]));
    assert!(s.has_keyword(hulkling, Keyword::Reach));
    assert!(s.has_keyword(hulkling, Keyword::Flying));
    assert_eq!(pt(&s, hulkling), (4, 4));

    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let c = s.characteristics(hulkling).unwrap();
    assert!(c.has_subtype("Skrull") && c.is_legendary());
    assert!(!s.has_keyword(hulkling, Keyword::Reach));
}

/// Human Torch: flying, double strike and haste after a noncreature spell.
#[test]
fn human_torch_flames_on_after_a_noncreature_spell() {
    let s = plenty(
        Scenario::new().hand(P0, &[HUMAN_TORCH, LIGHTNING_BOLT, BEAR_CUB]),
        P0,
    )
    .build();
    let s = red_1_play(&s, &HUMAN_TORCH, vec![]);
    let s = red_1_play(&s, &BEAR_CUB, vec![]);
    let torch = bf(&s, P0, &HUMAN_TORCH);
    let quiet = red_1_combat(&s);
    assert!(quiet.stack.is_empty());
    let s = red_1_play(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = resolve_top(&red_1_combat(&s));
    for k in [Keyword::Flying, Keyword::DoubleStrike, Keyword::Haste] {
        assert!(s.has_keyword(torch, k));
    }
    let s = red_1_swing(&s, &[torch]);
    assert!(s.object(torch).unwrap().is_attacking());
}

/// ... and {R}{G}{W}{U} as he attacks hurts each other opponent: there is
/// none with two players, so only the combat damage is dealt.
#[test]
fn human_torch_has_no_other_opponent_to_burn() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMAN_TORCH, MOUNTAIN, FOREST, PLAINS, ISLAND])
        .build();
    let torch = bf(&s, P0, &HUMAN_TORCH);
    let lands: Vec<ObjectId> = [MOUNTAIN, FOREST, PLAINS, ISLAND]
        .iter()
        .map(|l| bf(&s, P0, l))
        .collect();
    let asked = resolve_top(&red_1_swing(&s, &[torch]));
    for paid in [true, false] {
        let s = pay(&asked, P0, paid.then(|| Payment::tap(&lands)));
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
        assert_eq!(s.object(lands[0]).unwrap().tapped, paid);
    }
}

/// Inspired Fire: {1} less per card drawn this turn, never less than {R}.
#[test]
fn inspired_fire_costs_less_for_cards_drawn() {
    let start = |draw: bool, pool: &str| {
        let mut s = Scenario::new()
            .hand(P0, &[INSPIRED_FIRE])
            .library(P0, &[ISLAND; 4])
            .battlefield(P1, &[SERRA_ANGEL]);
        if draw {
            s = s.hand(P0, &[ANCESTRAL_RECALL]).mana(P0, ManaType::Blue, 1);
        }
        let mut s = pool_for(s, P0, pool).build();
        if draw {
            s = red_1_play(&s, &ANCESTRAL_RECALL, vec![Target::Player(P0)]);
        }
        let angel = bf(&s, P1, &SERRA_ANGEL);
        try_cast(
            &s,
            P0,
            &INSPIRED_FIRE,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
    };
    assert!(start(false, "{2}{R}").is_err());
    let s = resolve_top(&start(false, "{3}{R}").unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(start(true, "{R}").is_ok(), "three cards drawn");
}

/// Intrepid Ace: 4/1, but 2/1 while attacking or blocking.
#[test]
fn intrepid_ace_is_smaller_in_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[INTREPID_ACE])
        .battlefield(P1, &[INTREPID_ACE])
        .build();
    let mine = bf(&s, P0, &INTREPID_ACE);
    let theirs = bf(&s, P1, &INTREPID_ACE);
    assert_eq!(pt(&s, mine), (4, 1));
    let s = red_1_swing(&s, &[mine]);
    assert_eq!(pt(&s, mine), (2, 1));
    assert_eq!(pt(&s, theirs), (4, 1));
    let s = block(&to_declare_blockers(&s), P1, theirs, mine);
    assert_eq!(pt(&s, theirs), (2, 1));
}

/// Iron Fist: 5 damage divided among up to five targets, then five
/// counters; no target at all still gives the counters.
#[test]
fn iron_fist_hero_for_hire_divides_five_damage() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[IRON_FIST_HERO_FOR_HIRE])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
        "{7}{R}",
    )
    .build();
    let fist = bf(&s, P0, &IRON_FIST_HERO_FOR_HIRE);
    let bear = Target::Object(bf(&s, P1, &BEAR_CUB));
    let up = |targets| use_ability(&s, P0, &IRON_FIST_HERO_FOR_HIRE, "Power-up", targets);
    let face = Target::Player(P1);
    assert!(up(vec![bear, face]).is_err(), "all 5 must be divided");
    let t = resolve_top(&up(vec![bear, bear, face, face, face]).unwrap());
    assert!(t.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(t.player(P1).life, 17);
    assert_eq!(pt(&t, fist), (7, 7));
    let t = resolve_top(&up(vec![]).unwrap());
    assert_eq!(t.player(P1).life, 20);
    assert_eq!(pt(&t, fist), (7, 7));
}

#[test]
fn iron_fist_hero_for_hire_has_prowess() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[IRON_FIST_HERO_FOR_HIRE])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let s = red_1_play(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, bf(&s, P0, &IRON_FIST_HERO_FOR_HIRE)), (3, 3));
}

/// Iron Man: attackers get +1/+0, himself included; red spells build robots.
#[test]
fn iron_man_tony_stark_leads_and_builds() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[IRON_MAN_TONY_STARK, BEAR_CUB, HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT, GIANT_GROWTH]),
        P0,
    )
    .build();
    let iron = bf(&s, P0, &IRON_MAN_TONY_STARK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let c = s.characteristics(iron).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    let s = red_1_play(&s, &GIANT_GROWTH, vec![Target::Object(giant)]);
    let robots = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Robot Hero Token")
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    assert!(robots(&s).is_empty(), "a green spell");
    let s = red_1_play(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let robot = robots(&s)[0];
    assert_eq!(pt(&s, robot), (2, 1));
    assert!(s.has_keyword(robot, Keyword::Flying));
    let c = s.characteristics(robot).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_subtype("Hero") && c.has_subtype("Robot"));
    assert!(c.colors.is_empty());
    let s = red_1_swing(&s, &[iron, bear]);
    assert_eq!(pt(&s, iron), (4, 3));
    assert_eq!(pt(&s, bear), (3, 2));
    assert_eq!(pt(&s, giant), (6, 6), "not attacking");
}

/// Jack of Hearts: his last power to each creature as he dies.
#[test]
fn jack_of_hearts_volatile_hero_explodes() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[JACK_OF_HEARTS_VOLATILE_HERO, SERRA_ANGEL])
            .counters(
                P0,
                &JACK_OF_HEARTS_VOLATILE_HERO,
                CounterKind::PlusOnePlusOne,
                1,
            )
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let jack = bf(&s, P0, &JACK_OF_HEARTS_VOLATILE_HERO);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = red_1_play(&s, &LIGHTNING_BOLT, vec![Target::Object(jack)]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn jack_of_hearts_volatile_hero_powers_up() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[JACK_OF_HEARTS_VOLATILE_HERO])
            .hand(P0, &[FOREST, FOREST])
            .library(P0, &[ISLAND; 4]),
        P0,
        "{4}{R}{R}",
    )
    .build();
    let up = use_ability(&s, P0, &JACK_OF_HEARTS_VOLATILE_HERO, "Power-up", vec![]);
    let s = resolve_top(&up.unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(pt(&s, bf(&s, P0, &JACK_OF_HEARTS_VOLATILE_HERO)), (4, 4));
}

/// Karolina Dean: {W}{U}{B}{R}{G} for anything but spells from your hand.
#[test]
fn karolina_dean_runaway_adds_mana_not_for_your_hand() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[KAROLINA_DEAN_RUNAWAY, EXTREMIS_ELITE])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &[THINK_TWICE])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let pool = &s.player(P0).mana_pool;
    use ManaType::*;
    for m in [White, Blue, Black, Red, Green] {
        assert_eq!(pool.get(m), 1);
    }
    assert_eq!(pool.total(), 5);
    let at = || vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, at(), Payment::from_pool()).is_err());
    let t = use_ability(&s, P0, &EXTREMIS_ELITE, "Power-up", at()).unwrap();
    assert_eq!(t.player(P0).mana_pool.total(), 0, "an ability");
    let twice = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, twice, vec![], flashback).is_ok(),
        "a spell from the graveyard"
    );
    // Not in the second main phase.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}

/// Killmonger: +1/+0 per artifact defending player controls; his combat
/// damage costs them one, of their choice, and makes you a Treasure.
#[test]
fn killmonger_ruthless_usurper_takes_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[KILLMONGER_RUTHLESS_USURPER, SOL_RING])
        .battlefield(P1, &[MEMNITE, SOL_RING, FOREST])
        .build();
    let kill = bf(&s, P0, &KILLMONGER_RUTHLESS_USURPER);
    let memnite = bf(&s, P1, &MEMNITE);
    let s = resolve_top(&red_1_swing(&s, &[kill]));
    assert_eq!(pt(&s, kill), (5, 3));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 15);
    let s = choose(&resolve_top(&s), P1, vec![memnite]);
    assert!(s.find_in_graveyard(P1, &MEMNITE).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert_eq!(red_1_treasures(&s, P0), 1);
}

#[test]
fn killmonger_ruthless_usurper_makes_a_treasure_with_nothing_to_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[KILLMONGER_RUTHLESS_USURPER])
        .build();
    let kill = bf(&s, P0, &KILLMONGER_RUTHLESS_USURPER);
    let s = resolve_stack(&red_1_swing(&s, &[kill]));
    assert_eq!(pt(&s, kill), (3, 3));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(red_1_treasures(&s, P0), 1);
}

/// Lady Loki: the spell is exiled, the difference in mana value is dealt
/// either way round, and the card may be cast free.
#[test]
fn lady_loki_agent_of_chaos_swaps_the_first_spell() {
    let start = |hand: &[OracleId], library: &[OracleId]| {
        plenty(
            Scenario::new()
                .battlefield(P0, &[LADY_LOKI_AGENT_OF_CHAOS])
                .hand(P0, hand)
                .library(P0, library),
            P0,
        )
        .build()
    };
    let bolt = |s: &GameState| {
        let at = vec![Target::Player(P1)];
        cast(s, P0, &LIGHTNING_BOLT, at, Payment::from_pool())
    };
    // 1 against 5.
    let s = start(
        &[LIGHTNING_BOLT, LIGHTNING_BOLT],
        &[FOREST, SERRA_ANGEL, ISLAND],
    );
    let asked = resolve_top(&bolt(&s));
    assert_eq!(asked.player(P1).life, 16);
    exiled(&asked, &LIGHTNING_BOLT);
    exiled(&asked, &FOREST);
    assert_eq!(asked.player(P0).library.len(), 1);
    let angel = red_1_free_cast(&asked);
    let s = resolve_stack(&cast_from(&asked, P0, angel, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 16, "the Bolt never resolved");
    // The second one resolves.
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_stack(&s).player(P1).life, 13);
    // Declined, the card stays in exile and can't be cast later.
    let s = resolve_stack(&option(&asked, P0, 0));
    let angel = exiled(&s, &SERRA_ANGEL);
    assert!(cast_from(&s, P0, angel, vec![], Payment::from_pool()).is_err());

    // A Villain spell counts: 5 against 1.
    let s = start(&[LIVING_LASER], &[LIGHTNING_BOLT, ISLAND]);
    let s = cast(&s, P0, &LIVING_LASER, vec![], Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P1).life, 16);
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &LIVING_LASER)
            .is_none()
    );

    // Another creature or artifact spell doesn't, nor does it use up the
    // first.
    let s = start(&[BEAR_CUB, SOL_RING, LIGHTNING_BOLT], &[SOL_RING]);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = cast(
        &resolve_stack(&s),
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&bolt(&resolve_stack(&s)));
    assert_eq!(s.player(P1).life, 20, "1 and 1: no difference");
    red_1_free_cast(&s);
}

/// X counts in the spell's mana value (202.3e); with no nonland card left
/// the other number is 0 (107.2).
#[test]
fn lady_loki_agent_of_chaos_counts_x_and_an_empty_library() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[LADY_LOKI_AGENT_OF_CHAOS])
            .hand(P0, &[BLAZE])
            .library(P0, &[FOREST, ISLAND]),
        P0,
        "{4}{R}",
    )
    .build();
    let at = vec![Target::Player(P1)];
    let s = resolve_stack(&cast_x(&s, P0, &BLAZE, at, 4, Payment::from_pool()));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 15);
    assert!(s.player(P0).library.is_empty());
    exiled(&s, &BLAZE);
}

/// Lady Spider: a counter on a Spider you control per card you discard.
#[test]
fn lady_spider_maybelle_reilly_grows_spiders_on_discards() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[LADY_SPIDER_MAYBELLE_REILLY, GIANT_SPIDER, BEAR_CUB])
        .battlefield(P1, &[GIANT_SPIDER])
        .hand(P0, &[FOREST])
        .build();
    let spider = bf(&s, P0, &GIANT_SPIDER);
    let theirs = bf(&s, P1, &GIANT_SPIDER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..Payment::default()
    };
    let s = activate(&s, P0, discarder, 0, vec![], payment).unwrap();
    for wrong in [theirs, bear] {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(spider)]));
    assert_eq!(red_1_plus(&s, spider), 1);
}

/// Living Laser: a nonlegendary attacking copy per card discarded this
/// turn, exiled at the next end step.
#[test]
fn living_laser_multiplies_by_discards() {
    for n in [0usize, 2] {
        let s = Scenario::new()
            .permanent(P0, discarder())
            .battlefield(P0, &[LIVING_LASER])
            .hand(P0, &[FOREST; 2])
            .build();
        let laser = bf(&s, P0, &LIVING_LASER);
        let mut s = s;
        for _ in 0..n {
            s = discard_for_life(&s, s.player(P0).hand[0]);
        }
        let s = resolve_stack(&red_1_swing(&s, &[laser]));
        assert!(s.pending.is_none());
        let all = s.find_all_on_battlefield(P0, &LIVING_LASER);
        assert_eq!(all.len(), 1 + n, "no legend rule");
        for id in all.iter().filter(|id| **id != laser) {
            let o = s.object(*id).unwrap();
            assert!(o.tapped && o.is_attacking());
            let c = s.characteristics(*id).unwrap();
            assert!(!c.is_legendary() && c.has_subtype("Villain"));
            assert_eq!(pt(&s, *id), (4, 4));
        }
        assert!(s.stack.is_empty(), "the tokens never attacked (508.3a)");
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.player(P1).life, 20 - 4 * (1 + n as i32));
        assert_eq!(s.find_all_on_battlefield(P0, &LIVING_LASER).len(), 1 + n);
        let s = through_end_step(&s);
        assert_eq!(s.find_all_on_battlefield(P0, &LIVING_LASER), vec![laser]);
    }
}

/// Batroc gone in response: his power as he last was on the battlefield.
#[test]
fn batroc_the_leaper_deals_his_last_known_power() {
    let s = plenty(Scenario::new().hand(P0, &[BATROC_THE_LEAPER, UNSUMMON]), P0).build();
    let s = resolve_top(&cast(&s, P0, &BATROC_THE_LEAPER, vec![], red_1_kicked(1)));
    let batroc = bf(&s, P0, &BATROC_THE_LEAPER);
    assert_eq!(pt(&s, batroc), (3, 3));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = red_1_play(&s, &UNSUMMON, vec![Target::Object(batroc)]);
    assert!(s.find_in_hand(P0, &BATROC_THE_LEAPER).is_some());
    assert_eq!(s.player(P1).life, 17);
}

/// P0 with `card` and Sen Triplets, in the main phase of a turn they may
/// cast from P1's hand (which holds `theirs`); P0's triggers have resolved.
fn red_1_triplets(card: &OracleId, theirs: &OracleId) -> GameState {
    let s = Scenario::new()
        .step(Step::Untap)
        .turn(2)
        .battlefield(P0, &[SEN_TRIPLETS, card.clone(), FOREST, FOREST])
        .hand(P1, std::slice::from_ref(theirs))
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST; 6])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    resolve_stack(&s)
}

/// Rule 601.2a: an opponent's hand isn't your hand.
#[test]
fn alex_wilder_runaway_counts_an_opponents_hand() {
    let s = red_1_triplets(&ALEX_WILDER_RUNAWAY, &GRIZZLY_BEARS);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_stack(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 2));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn karolina_dean_runaway_pays_for_a_spell_from_an_opponents_hand() {
    let s = red_1_triplets(&KAROLINA_DEAN_RUNAWAY, &SHOCK);
    assert_eq!(s.player(P0).mana_pool.total(), 5);
    let at = || vec![Target::Player(P1)];
    let mine = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, mine, at(), Payment::from_pool()).is_err());
    let theirs = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast_from(&s, P0, theirs, at(), Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// "Return this card from your graveyard": exiled in response, it stays in
/// exile, paid for or not (400.7).
#[test]
fn asgardian_inspiration_doesnt_return_from_exile() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[ASGARDIAN_INSPIRATION])
            .hand(P0, &[LIGHTNING_BOLT, CREMATE])
            .unknown_library(P0, 3),
        P0,
    )
    .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    let card = s.find_in_graveyard(P0, &ASGARDIAN_INSPIRATION).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CREMATE,
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P0, Some(Payment::from_pool()))
    } else {
        s
    };
    exiled(&s, &ASGARDIAN_INSPIRATION);
    assert!(s.find_in_hand(P0, &ASGARDIAN_INSPIRATION).is_none());
}

/// Rule 608.2b: an illegal first target neither grows nor deals damage; an
/// illegal second one doesn't stop the first from growing.
#[test]
fn bionic_blow_with_one_target_gone() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[BIONIC_BLOW, UNSUMMON])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT]),
        P0,
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let both = vec![Target::Object(bear), Target::Object(giant)];
    let s = cast_x(&s, P0, &BIONIC_BLOW, both, 2, Payment::from_pool());
    let t = red_1_play(&s, &UNSUMMON, vec![Target::Object(bear)]);
    assert_eq!(t.object(giant).unwrap().damage, 0);
    let t = red_1_play(&s, &UNSUMMON, vec![Target::Object(giant)]);
    assert_eq!(pt(&t, bear), (4, 2));
}

/// The exiled card is playable that turn only.
#[test]
fn daredevil_fearless_fighter_card_lasts_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DAREDEVIL_FEARLESS_FIGHTER])
        .library(P0, &[FOREST, ISLAND, ISLAND])
        .unknown_library(P1, 3)
        .build();
    let hero = bf(&s, P0, &DAREDEVIL_FEARLESS_FIGHTER);
    let s = resolve_top(&red_1_swing(&s, &[hero]));
    let land = GameAction::play_land(P0, exiled(&s, &FOREST)).build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
}

/// X is read as the trigger resolves, or as she last was (608.2h).
#[test]
fn firebird_blazing_ranger_gone_still_boosts() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREBIRD_BLAZING_RANGER, BEAR_CUB, ISLAND])
        .counters(P0, &FIREBIRD_BLAZING_RANGER, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[UNSUMMON])
        .build();
    let firebird = bf(&s, P0, &FIREBIRD_BLAZING_RANGER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let island = bf(&s, P0, &ISLAND);
    let s = red_1_swing(&s, &[firebird, bear]);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(firebird)],
        Payment::tap(&[island]),
    );
    assert_eq!(pt(&resolve_stack(&s), bear), (5, 2));
}

/// With no such card X is 0: flying all the same.
#[test]
fn flame_on_with_an_empty_graveyard_still_lifts() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FLAME_ON])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = red_1_play(&s, &FLAME_ON, vec![Target::Object(bear)]);
    assert_eq!(pt(&s, bear), (2, 2));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Lady Loki is a Villain spell herself: cast first, she uses up the turn's
/// first (601.2i counts spells cast before she was there).
#[test]
fn lady_loki_agent_of_chaos_counts_herself() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[LADY_LOKI_AGENT_OF_CHAOS, LIGHTNING_BOLT])
            .library(P0, &[SERRA_ANGEL]),
        P0,
    )
    .build();
    let s = red_1_play(&s, &LADY_LOKI_AGENT_OF_CHAOS, vec![]);
    let at = vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, at, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// The spell countered in response: it stays in the graveyard, and its mana
/// value as it last was on the stack still counts (608.2h).
#[test]
fn lady_loki_agent_of_chaos_after_the_spell_was_countered() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LADY_LOKI_AGENT_OF_CHAOS])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[SERRA_ANGEL])
            .hand(P1, &[COUNTERSPELL])
            .mana(P1, ManaType::Blue, 2),
        P0,
    )
    .build();
    let at = vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, at, Payment::from_pool());
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "5 less 1");
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    red_1_free_cast(&s);
}

/// "Whenever you discard a card": once per card, unlike "one or more".
#[test]
fn lady_spider_maybelle_reilly_triggers_for_each_card() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LADY_SPIDER_MAYBELLE_REILLY])
            .hand(P0, &[FAITHLESS_LOOTING])
            .library(P0, &[FOREST, ISLAND, ISLAND]),
        P0,
    )
    .build();
    let spider = bf(&s, P0, &LADY_SPIDER_MAYBELLE_REILLY);
    let mut s = red_1_play(&s, &FAITHLESS_LOOTING, vec![]);
    for _ in 0..2 {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Object(spider)]);
        }
    }
    assert_eq!(s.stack.len(), 2);
    assert_eq!(red_1_plus(&resolve_stack(&s), spider), 2);
}

/// Gone in response, Living Laser is copied as it last was (608.2h).
#[test]
fn living_laser_copies_itself_after_leaving() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[LIVING_LASER, ISLAND])
        .hand(P0, &[FOREST, UNSUMMON])
        .build();
    let laser = bf(&s, P0, &LIVING_LASER);
    let island = bf(&s, P0, &ISLAND);
    let s = discard_for_life(&s, s.find_in_hand(P0, &FOREST).unwrap());
    let s = red_1_swing(&s, &[laser]);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(laser)],
        Payment::tap(&[island]),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &LIVING_LASER).is_some());
    let token = bf(&s, P0, &LIVING_LASER);
    assert!(s.object(token).unwrap().is_attacking());
}

/// "At the beginning of combat on your turn", not the opponent's.
#[test]
fn human_torch_and_alicia_masters_wait_for_your_turn() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[HUMAN_TORCH, ALICIA_MASTERS_SKILLED_SCULPTOR])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let s = red_1_play(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(red_1_treasures(&s, P0), 0);
    assert!(!s.has_keyword(bf(&s, P0, &HUMAN_TORCH), Keyword::Flying));
}

fn object_targets(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Lots of mana, the cards in hand, a library to draw from.
fn with_hand(cards: &[OracleId]) -> Scenario {
    plenty(Scenario::new(), P0)
        .hand(P0, cards)
        .unknown_library(P1, 10)
}

fn subtype(s: &GameState, id: ObjectId, subtype: &str) -> bool {
    s.characteristics(id).unwrap().has_subtype(subtype)
}

/// How many tokens `player` controls.
fn tokens(s: &GameState, player: PlayerId) -> usize {
    s.objects_matching(&ObjectFilter::permanent().token(true), P0, None)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().controller == player)
        .count()
}

/// To combat, up to a trigger's targets or the stack.
fn to_combat_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    })
}

#[test]
fn living_lightning_charged_up_boosts_another_creature_of_yours() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_LIGHTNING_CHARGED_UP, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let me = bf(&s, P0, &LIVING_LIGHTNING_CHARGED_UP);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(me, Keyword::Flying) && s.has_keyword(me, Keyword::Haste));
    let s = to_combat_trigger(&s);
    let targets = |id| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: object_targets(id),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(targets(me).is_err(), "another");
    assert!(targets(giant).is_err(), "you control");
    let s = resolve_top(&targets(bears).unwrap());
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn lokis_scepter_takes_a_creature_until_end_of_turn() {
    let s = with_hand(&[LOKIS_SCEPTER])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &LOKIS_SCEPTER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, object_targets(bears)));
    let o = s.object(bears).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(subtype(&s, bears, "Villain") && subtype(&s, bears, "Bear"));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert!(!subtype(&s, bears, "Villain"));
    assert!(!s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn lokis_scepter_makes_any_color() {
    let s = Scenario::new().battlefield(P0, &[LOKIS_SCEPTER]).build();
    let id = bf(&s, P0, &LOKIS_SCEPTER);
    let s = activate_for_mana(&s, P0, id, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(id).unwrap().tapped);
}

#[test]
fn loki_god_of_lies_steals_untaps_and_hastes_on_your_turn() {
    let s = with_hand(&[GIANT_GROWTH])
        .battlefield(P0, &[LOKI_GOD_OF_LIES])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        object_targets(bears),
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger above the spell");
    let s = resolve_top(&s);
    let o = s.object(bears).unwrap();
    assert_eq!((o.controller, o.tapped), (P0, false));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (5, 5));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// On another turn it's neither untapped nor given haste.
#[test]
fn loki_god_of_lies_on_the_opponents_turn_only_takes_control() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[LOKI_GOD_OF_LIES])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        object_targets(bears),
        Payment::from_pool(),
    ));
    let o = s.object(bears).unwrap();
    assert_eq!((o.controller, o.tapped), (P0, true));
    assert!(!s.has_keyword(bears, Keyword::Haste));
}

/// "Only a single creature": not two creatures, not a player.
#[test]
fn loki_god_of_lies_ignores_other_targets() {
    let s = with_hand(&[TWIN_BOLT, LIGHTNING_BOLT, TWIN_BOLT])
        .battlefield(P0, &[LOKI_GOD_OF_LIES])
        .battlefield(P1, &[HILL_GIANT, RUNE_SCARRED_DEMON])
        .build();
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let demon = Target::Object(bf(&s, P1, &RUNE_SCARRED_DEMON));
    let both = cast(&s, P0, &TWIN_BOLT, vec![giant, demon], Payment::from_pool());
    assert_eq!(both.stack.len(), 1);
    let face = vec![Target::Player(P1)];
    let player = cast(&s, P0, &LIGHTNING_BOLT, face, Payment::from_pool());
    assert_eq!(player.stack.len(), 1);
    let mixed = vec![giant, Target::Player(P1)];
    let mixed = cast(&s, P0, &TWIN_BOLT, mixed, Payment::from_pool());
    assert_eq!(mixed.stack.len(), 1);
    // Both points on one creature: one target.
    let one = cast(&s, P0, &TWIN_BOLT, vec![giant, giant], Payment::from_pool());
    assert_eq!(one.stack.len(), 2);
}

#[test]
fn luke_cage_hero_for_hire_makes_a_treasure_each_combat_of_yours() {
    let s = Scenario::new()
        .battlefield(P0, &[LUKE_CAGE_HERO_FOR_HIRE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&to_combat_trigger(&s));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert_eq!(tokens(&s, P0), 1);
    // Not on the opponent's turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert_eq!(tokens(&s, P0), 1);
}

#[test]
fn marvelous_melee_deals_six() {
    let s = with_hand(&[MARVELOUS_MELEE])
        .battlefield(P1, &[RUNE_SCARRED_DEMON])
        .build();
    let demon = bf(&s, P1, &RUNE_SCARRED_DEMON);
    let s = play(&s, P0, &MARVELOUS_MELEE, object_targets(demon));
    assert!(s.find_in_graveyard(P1, &RUNE_SCARRED_DEMON).is_some());
}

#[test]
fn marvelous_melee_landcycles_for_a_basic() {
    let s = with_hand(&[MARVELOUS_MELEE])
        .library(P0, &[CITY_OF_BRASS, MOUNTAIN, GRIZZLY_BEARS])
        .build();
    let id = s.find_in_hand(P0, &MARVELOUS_MELEE).unwrap();
    let i = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let city = find_in_library(&s, P0, &CITY_OF_BRASS).unwrap();
    let nonbasic = GameAction::ChooseObjects {
        player: P0,
        objects: vec![city],
    };
    assert!(
        apply(&s, nonbasic, &ApplyFlags::NONE).is_err(),
        "basic only"
    );
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &MARVELOUS_MELEE).is_some());
}

#[test]
fn mjolnirs_might_burns_and_exiles_a_card_to_play_until_your_next_turn_ends() {
    let s = with_hand(&[MJOLNIRS_MIGHT])
        .library(P0, &[MOUNTAIN, SHOCK, SHOCK, SHOCK])
        .build();
    let s = play(&s, P0, &MJOLNIRS_MIGHT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 16);
    let mountain = exiled(&s, &MOUNTAIN);
    let now = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(now.find_on_battlefield(P0, &MOUNTAIN).is_some());
    // Still on your next turn, not on the one after.
    let next = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PostcombatMain
    });
    act(&next, GameAction::play_land(P0, mountain).build());
    let late = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    let action = GameAction::play_land(P0, mountain).build();
    assert!(apply(&late, action, &ApplyFlags::NONE).is_err());
}

#[test]
fn mjolnirs_might_may_target_only_a_player() {
    let s = with_hand(&[MJOLNIRS_MIGHT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let pool = Payment::from_pool;
    assert!(try_cast(&s, P0, &MJOLNIRS_MIGHT, object_targets(bears), pool()).is_err());
    assert!(try_cast(&s, P0, &MJOLNIRS_MIGHT, vec![Target::Player(P0)], pool()).is_ok());
}

#[test]
fn molly_hayes_runaway_powers_up_once() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOLLY_HAYES_RUNAWAY])
        .library(P0, &[SHOCK, SHOCK])
        .build();
    let molly = bf(&s, P0, &MOLLY_HAYES_RUNAWAY);
    let i = ability_index(&s, molly, "Power-up");
    let s = resolve_top(&activate(&s, P0, molly, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&s, molly), 2);
    let shock = exiled(&s, &SHOCK);
    assert!(
        activate(&s, P0, molly, i, vec![], Payment::from_pool()).is_err(),
        "only once"
    );
    let face = vec![Target::Player(P1)];
    let s = resolve_top(&cast_from(&s, P0, shock, face, Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
}

/// The turn she enters it costs {5}{R} less {2}{R}: {3}.
#[test]
fn molly_hayes_runaway_costs_less_the_turn_she_enters() {
    let s = Scenario::new()
        .hand(P0, &[MOLLY_HAYES_RUNAWAY])
        .library(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = play(&s, P0, &MOLLY_HAYES_RUNAWAY, vec![]);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let s = resolve_top(&use_ability(&s, P0, &MOLLY_HAYES_RUNAWAY, "Power-up", vec![]).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(plus(&s, bf(&s, P0, &MOLLY_HAYES_RUNAWAY)), 2);
}

#[test]
fn molten_lavamancer_makes_one_elemental_each_turn() {
    let s = with_hand(&[SHOCK, SHOCK])
        .battlefield(P0, &[MOLTEN_LAVAMANCER])
        .build();
    let me = bf(&s, P0, &MOLTEN_LAVAMANCER);
    let face = || vec![Target::Player(P1)];
    let s = resolve_stack(&cast(&s, P0, &SHOCK, face(), Payment::from_pool()));
    assert_eq!(pt(&s, me), (3, 4), "prowess");
    assert_eq!(tokens(&s, P0), 1);
    let token = s
        .objects_matching(&ObjectFilter::permanent().token(true), P0, None)
        .remove(0);
    assert_eq!(pt(&s, token), (1, 1));
    assert!(subtype(&s, token, "Elemental"));
    let s = resolve_stack(&cast(&s, P0, &SHOCK, face(), Payment::from_pool()));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(tokens(&s, P0), 1, "only once each turn");
}

/// Not on their turn, not for damage to yourself or a creature, not for
/// combat damage.
#[test]
fn molten_lavamancer_ignores_other_damage() {
    let s = with_hand(&[SHOCK, SHOCK])
        .battlefield(P0, &[MOLTEN_LAVAMANCER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let me = bf(&s, P0, &MOLTEN_LAVAMANCER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let own = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(tokens(&resolve_stack(&own), P0), 0);
    let creature = cast(&s, P0, &SHOCK, object_targets(giant), Payment::from_pool());
    assert_eq!(tokens(&resolve_stack(&creature), P0), 0);
    let hit = hit_unblocked(&s, me);
    assert_eq!(hit.player(P1).life, 18);
    assert!(hit.stack.is_empty());

    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[MOLTEN_LAVAMANCER])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(tokens(&s, P0), 0, "during your turn");
}

fn nico(library: &[OracleId]) -> GameState {
    let s = with_hand(&[ISLAND, SHOCK])
        .battlefield(P0, &[NICO_MINORU_RUNAWAY])
        .library(P0, library)
        .build();
    let nico = bf(&s, P0, &NICO_MINORU_RUNAWAY);
    let i = ability_index(&s, nico, "Exile cards");
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(island)],
        ..Payment::from_pool()
    };
    let s = activate(&s, P0, nico, i, vec![], payment).unwrap();
    assert!(s.object(nico).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    resolve_top(&s)
}

#[test]
fn nico_minoru_runaway_casts_the_first_nonland_card_free() {
    let s = nico(&[MOUNTAIN, FOREST, HILL_GIANT, SHOCK]);
    let giant = exiled(&s, &HILL_GIANT);
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
    let pool = s.player(P0).mana_pool.total();
    let s = cast_from(&s, P0, giant, vec![], free()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), pool);
    // Cast from exile: Nico deals 2 damage to each opponent.
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

#[test]
fn nico_minoru_runaway_declined_the_card_stays_in_exile() {
    let s = nico(&[MOUNTAIN, HILL_GIANT, SHOCK]);
    let giant = exiled(&s, &HILL_GIANT);
    let s = option(&s, P0, 0);
    assert_eq!(s.exile.len(), 2);
    assert!(
        cast_from(&s, P0, giant, vec![], Payment::from_pool()).is_err(),
        "not later"
    );
}

#[test]
fn nico_minoru_runaway_ignores_spells_from_hand() {
    let s = with_hand(&[SHOCK])
        .battlefield(P0, &[NICO_MINORU_RUNAWAY])
        .build();
    let face = vec![Target::Player(P1)];
    let s = cast(&s, P0, &SHOCK, face, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn nova_flame_grows_a_creature_that_then_burns_the_others() {
    let s = with_hand(&[NOVA_FLAME])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT, RUNE_SCARRED_DEMON])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let theirs = s.find_in_hand(P0, &NOVA_FLAME).unwrap();
    assert!(cast_from(&s, P0, theirs, object_targets(giant), Payment::from_pool()).is_err());
    let pool = Payment::from_pool;
    let x1 = resolve_top(&cast_x(
        &s,
        P0,
        &NOVA_FLAME,
        object_targets(bears),
        1,
        pool(),
    ));
    assert_eq!(pt(&x1, bears), (3, 3), "undamaged itself");
    assert_eq!(x1.object(bears).unwrap().damage, 0);
    assert!(x1.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert!(x1.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(
        x1.object(bf(&x1, P1, &RUNE_SCARRED_DEMON)).unwrap().damage,
        3
    );
    assert_eq!(x1.player(P1).life, 20);
    let x0 = resolve_top(&cast_x(
        &s,
        P0,
        &NOVA_FLAME,
        object_targets(bears),
        0,
        pool(),
    ));
    assert_eq!(plus(&x0, bears), 0);
    assert_eq!(x0.object(giant).unwrap().damage, 2);
}

#[test]
fn origin_of_thor_first_chapter_loots() {
    let s = with_hand(&[ORIGIN_OF_THOR, FOREST])
        .library(P0, &[ISLAND, MOUNTAIN, SHOCK])
        .build();
    let s = resolve_top(&play(&s, P0, &ORIGIN_OF_THOR, vec![]));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let no = choose(&s, P0, vec![]);
    assert_eq!(
        (no.player(P0).hand.len(), no.player(P0).library.len()),
        (1, 3)
    );
    let yes = choose(&s, P0, vec![forest]);
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(yes.player(P0).hand.len(), 2);
}

/// With nothing to discard, nothing is drawn.
#[test]
fn origin_of_thor_first_chapter_with_an_empty_hand() {
    let s = with_hand(&[ORIGIN_OF_THOR])
        .library(P0, &[ISLAND, MOUNTAIN])
        .build();
    let s = resolve_top(&play(&s, P0, &ORIGIN_OF_THOR, vec![]));
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn origin_of_thor_second_and_third_chapters() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[ORIGIN_OF_THOR, GRIZZLY_BEARS, FOREST, FOREST])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(plus(&s, bears), 0);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    // Two spells, two counters, each on a creature you control.
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        object_targets(bears),
        Payment::tap(&forests[..1]),
    );
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: object_targets(giant),
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, object_targets(bears))
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, bears), 1);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        object_targets(bears),
        Payment::tap(&forests[1..]),
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, object_targets(bears))
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, bears), 2);
    // Chapter III, on your next turn: 4 damage.
    let s = advance_until(&s, |s| {
        s.turn.number > 3
            && s.turn.active_player == P0
            && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, object_targets(bears))
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 16));
    assert!(s.find_in_graveyard(P0, &ORIGIN_OF_THOR).is_some());
}

/// Chapter II's effect is only for that turn.
#[test]
fn origin_of_thor_second_chapter_ends_with_the_turn() {
    let s = chapter_two().build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = act(&s, GameAction::pass(P1));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = bf(&s, P0, &FOREST);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        object_targets(bears),
        Payment::tap(&[forest]),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

fn chapter_two() -> Scenario {
    Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[ORIGIN_OF_THOR, GRIZZLY_BEARS, FOREST])
        .hand(P0, &[GIANT_GROWTH])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
}

#[test]
fn photon_mighty_marvel_turns_damage_into_lasting_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[PHOTON_MIGHTY_MARVEL])
        .counters(P0, &PHOTON_MIGHTY_MARVEL, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P1, 5)
        .build();
    let photon = bf(&s, P0, &PHOTON_MIGHTY_MARVEL);
    let s = resolve_top(&hit_unblocked(&s, photon));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.pending.is_some(), "a color");
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Blue),
        3,
        "you don't lose it"
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn pick_up_the_pace_exiles_for_creatures_that_entered_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[RAGING_GOBLIN])
        .battlefield(P0, &[PICK_UP_THE_PACE, GRIZZLY_BEARS, MOUNTAIN])
        .library(P0, &[FOREST, SHOCK, HILL_GIANT])
        .unknown_library(P1, 5)
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAGING_GOBLIN,
        vec![],
        Payment::tap(&[mountain]),
    ));
    let goblin = bf(&s, P0, &RAGING_GOBLIN);
    let s = attack(&to_declare_attackers(&s), P0, &[goblin, bears], P1);
    assert_eq!(s.stack.len(), 1, "only the Goblin entered this turn");
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1);
    let forest = exiled(&s, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let played = act(&s, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    // On a later turn, only once you've attacked.
    let land = || GameAction::play_land(P0, forest).build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(apply(&s, land(), &ApplyFlags::NONE).is_err());
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(apply(&s, land(), &ApplyFlags::NONE).is_ok());
}

#[test]
fn power_boost_boosts_only_your_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[POWER_BOOST, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 2));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

#[test]
fn repulsor_rays_deals_three_to_a_creature() {
    let s = with_hand(&[REPULSOR_RAYS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let face = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &REPULSOR_RAYS, face, Payment::from_pool()).is_err());
    let s = play(&s, P0, &REPULSOR_RAYS, object_targets(giant));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn she_hulk_jennifer_walters_sacrifices_a_land_to_draw_and_grow() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHE_HULK_JENNIFER_WALTERS, MOUNTAIN, SOL_RING])
        .library(P0, &[SHOCK])
        .build();
    let me = bf(&s, P0, &SHE_HULK_JENNIFER_WALTERS);
    let i = ability_index(&s, me, "Sacrifice a land");
    let ring = sacrificing(bf(&s, P0, &SOL_RING));
    assert!(activate(&s, P0, me, i, vec![], ring).is_err());
    let land = sacrificing(bf(&s, P0, &MOUNTAIN));
    let s = activate(&s, P0, me, i, vec![], land).unwrap();
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(pt(&s, me), (5, 5));
}

#[test]
fn she_hulk_wallbreaker_grows_blocked_heroes_per_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                SHE_HULK_WALLBREAKER,
                POWER_BOOST,
                GRIZZLY_BEARS,
                QUICKSILVER_PIETRO_MAXIMOFF,
            ],
        )
        .battlefield(P1, &[HILL_GIANT, SPINED_WURM, WIND_DRAKE, SAVANNAH_LIONS])
        .build();
    let she = bf(&s, P0, &SHE_HULK_WALLBREAKER);
    let hero = bf(&s, P0, &QUICKSILVER_PIETRO_MAXIMOFF);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(she, Keyword::Trample) && s.has_keyword(hero, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Trample));
    let s = attack(&s, P0, &[she, hero, bears], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(
        &s,
        P1,
        &[
            (bf(&s, P1, &HILL_GIANT), hero),
            (bf(&s, P1, &SPINED_WURM), hero),
            (bf(&s, P1, &WIND_DRAKE), she),
            (bf(&s, P1, &SAVANNAH_LIONS), bears),
        ],
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "once per Hero, not for the Bears");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(plus(&s, hero), 2);
    assert_eq!(plus(&s, she), 1);
    assert_eq!(plus(&s, bears), 0);
}

#[test]
fn sifs_spearmaster_deals_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SIFS_SPEARMASTER, POWER_BOOST])
        .build();
    let itself = vec![Target::Player(P0)];
    assert!(use_ability(&s, P0, &SIFS_SPEARMASTER, "target opponent", itself).is_err());
    let them = vec![Target::Player(P1)];
    let s = use_ability(&s, P0, &SIFS_SPEARMASTER, "target opponent", them).unwrap();
    assert!(s.object(bf(&s, P0, &SIFS_SPEARMASTER)).unwrap().tapped);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

#[test]
fn sky_cycle_deals_twice_the_vehicles() {
    let s = with_hand(&[SKY_CYCLE])
        .battlefield(P0, &[SKY_SKIFF])
        .battlefield(P1, &[RUNE_SCARRED_DEMON, SMUGGLERS_COPTER])
        .build();
    let demon = bf(&s, P1, &RUNE_SCARRED_DEMON);
    let s = play(&s, P0, &SKY_CYCLE, vec![]);
    let hit = resolve_top(&choose_targets(&s, P0, object_targets(demon)));
    assert_eq!(hit.object(demon).unwrap().damage, 4);
    // Up to one: none is fine.
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.object(demon).unwrap().damage, 0);
}

#[test]
fn sky_cycle_crews_with_two_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SKY_CYCLE, GRIZZLY_BEARS])
        .build();
    let cycle = bf(&s, P0, &SKY_CYCLE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = s
        .abilities_of(cycle)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, cycle, i, vec![], tapping(&[bears])).unwrap());
    assert_eq!(pt(&s, cycle), (4, 3));
    assert!(s.has_keyword(cycle, Keyword::Flying));
}

#[test]
fn smashing_spree_only_on_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SMASHING_SPREE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = attack(&s, P0, &[bears], P1);
    let paid = || Payment::tap(&lands);
    assert!(try_cast(&s, P0, &SMASHING_SPREE, object_targets(giant), paid()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMASHING_SPREE,
        object_targets(bears),
        paid(),
    ));
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn spider_man_hometown_hero_makes_a_small_creature_unblockable() {
    let s = with_hand(&[SPIDER_MAN_HOMETOWN_HERO])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SPINED_WURM])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let wurm = bf(&s, P1, &SPINED_WURM);
    let s = play(&s, P0, &SPIDER_MAN_HOMETOWN_HERO, vec![]);
    assert!(s.has_keyword(bf(&s, P0, &SPIDER_MAN_HOMETOWN_HERO), Keyword::Reach));
    let s = if s.pending.is_some() {
        let big = GameAction::ChooseTargets {
            player: P0,
            targets: object_targets(giant),
        };
        assert!(apply(&s, big, &ApplyFlags::NONE).is_err());
        choose_targets(&s, P0, object_targets(bears))
    } else {
        s
    };
    let s = resolve_stack(&s);
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(wurm, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(wurm, giant)]).is_ok());
}

/// Two cards discarded together: one trigger, 2 damage to any target.
#[test]
fn spider_man_new_champion_deals_as_much_as_was_discarded() {
    let s = with_hand(&[FAITHLESS_LOOTING])
        .battlefield(P0, &[SPIDER_MAN_NEW_CHAMPION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SHOCK, FOREST, ISLAND])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &FAITHLESS_LOOTING, vec![]);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, s.player(P0).hand.to_vec())
    } else {
        s
    };
    let creature = resolve_top(&choose_targets(&s, P0, object_targets(bears)));
    assert!(creature.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn spider_man_web_spinner_stops_a_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPIDER_MAN_WEB_SPINNER])
        .battlefield(P1, &[HILL_GIANT, SPINED_WURM])
        .build();
    let me = bf(&s, P0, &SPIDER_MAN_WEB_SPINNER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let wurm = bf(&s, P1, &SPINED_WURM);
    assert!(s.has_keyword(me, Keyword::DoubleStrike) && s.has_keyword(me, Keyword::Haste));
    let s = attack(&s, P0, &[me], P1);
    let s = resolve_top(&choose_targets(&s, P0, object_targets(giant)));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, me)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(wurm, me)]).is_ok());
}

#[test]
fn stick_fearless_mentor_exiles_for_your_own_damage_once_each_turn() {
    let s = with_hand(&[FLAME_RIFT, SHOCK, SHOCK])
        .battlefield(P0, &[STICK_FEARLESS_MENTOR])
        .library(P0, &[FOREST, ISLAND, ISLAND])
        .build();
    let them = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(resolve_stack(&them).exile.is_empty(), "only damage to you");
    let s = resolve_stack(&cast(&s, P0, &FLAME_RIFT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 16);
    let forest = exiled(&s, &FOREST);
    let s2 = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s2.player(P0).life, 14);
    assert_eq!(s2.exile.len(), 1, "only once each turn");
    let next = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let next = act(&next, GameAction::play_land(P0, forest).build());
    assert!(next.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn stick_fearless_mentor_ignores_an_opponents_source() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[STICK_FEARLESS_MENTOR])
        .unknown_library(P0, 3)
        .build();
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.stack.is_empty() && s.exile.is_empty());
}

#[test]
fn stilt_man_towering_terror_borrows_a_permanent_that_cant_be_sacrificed() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                STILT_MAN_TOWERING_TERROR,
                SCARLET_WITCH_WANDA_MAXIMOFF,
                WHIRLWIND_KILLER_CYCLONE,
                FOREST,
            ],
        )
        .battlefield(P1, &[MIND_STONE, MOUNTAIN, HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let stilt = bf(&s, P0, &STILT_MAN_TOWERING_TERROR);
    let whirlwind = bf(&s, P0, &WHIRLWIND_KILLER_CYCLONE);
    let stone = bf(&s, P1, &MIND_STONE);
    let s = attack(&to_declare_attackers(&s), P0, &[stilt, whirlwind], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = if s.pending.is_some() {
        for wrong in [MOUNTAIN, HILL_GIANT] {
            let action = GameAction::ChooseTargets {
                player: P0,
                targets: object_targets(bf(&s, P1, &wrong)),
            };
            assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
        }
        choose_targets(&s, P0, object_targets(stone))
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1, "once for both Villains");
    let s = resolve_top(&s);
    assert_eq!(s.object(stone).unwrap().controller, P0);
    // {1}, {T}, Sacrifice this artifact: Draw a card.
    let sacrifice = |s: &GameState, player: PlayerId, land: ObjectId| {
        let i = ability_index(s, stone, "Draw a card");
        activate(s, player, stone, i, vec![], Payment::tap(&[land]))
    };
    let forest = bf(&s, P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(sacrifice(&s, P0, forest).is_err());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::End);
    assert_eq!(s.object(stone).unwrap().controller, P0, "your next turn");
    assert!(sacrifice(&s, P0, forest).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.object(stone).unwrap().controller, P1);
    assert!(sacrifice(&s, P1, bf(&s, P1, &MOUNTAIN)).is_ok());
}

/// A non-Villain's damage doesn't trigger it.
#[test]
fn stilt_man_towering_terror_needs_a_villain() {
    let s = Scenario::new()
        .battlefield(P0, &[STILT_MAN_TOWERING_TERROR, HILL_GIANT])
        .battlefield(P1, &[MIND_STONE])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &HILL_GIANT));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn the_immortal_weapons_regrow_and_menace() {
    let s = with_hand(&[THE_IMMORTAL_WEAPONS, GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .graveyard(P0, &[SHOCK, FOREST])
        .graveyard(P1, &[OPT])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &THE_IMMORTAL_WEAPONS, vec![]);
    let s = if s.pending.is_some() {
        let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
        choose_targets(&s, P0, object_targets(shock))
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(creature.pending.is_none() && creature.stack.len() == 1);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, object_targets(giant)));
    assert_eq!(pt(&s, giant), (5, 3));
    assert!(s.has_keyword(giant, Keyword::Menace));
}

#[test]
fn the_vision_and_scarlet_witch_add_red_and_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_VISION_AND_SCARLET_WITCH, FOREST, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let me = bf(&s, P0, &THE_VISION_AND_SCARLET_WITCH);
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        s.objects_matching(
            &ObjectFilter::permanent().with_type(CardType::Artifact),
            P0,
            None
        )
        .contains(&me)
    );
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&lands)));
    assert_eq!(s.stack.len(), 1, "before the spell resolves");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(pt(&s, me), (4, 4));
}

#[test]
fn thor_asgards_avenger_adds_one_to_other_sources() {
    let s = with_hand(&[SHOCK, SHOCK, SHOCK])
        .battlefield(P0, &[THOR_ASGARDS_AVENGER, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, SPINED_WURM])
        .build();
    let thor = bf(&s, P0, &THOR_ASGARDS_AVENGER);
    let mine = bf(&s, P0, &HILL_GIANT);
    let theirs = bf(&s, P1, &HILL_GIANT);
    let face = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(face.player(P1).life, 17);
    let giant = play(&s, P0, &SHOCK, object_targets(theirs));
    assert!(giant.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let own = play(&s, P0, &SHOCK, object_targets(mine));
    assert_eq!(own.object(mine).unwrap().damage, 2);
    // Its own damage isn't raised, the Giant's is.
    assert_eq!(hit_unblocked(&s, thor).player(P1).life, 16);
    assert_eq!(hit_unblocked(&s, mine).player(P1).life, 16);
}

#[test]
fn thor_guardian_of_midgard_exiles_that_many_cards() {
    let s = with_hand(&[LIGHTNING_BOLT])
        .battlefield(P0, &[THOR_GUARDIAN_OF_MIDGARD])
        .library(P0, &[FOREST, SHOCK, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let thor = bf(&s, P0, &THOR_GUARDIAN_OF_MIDGARD);
    let s0 = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s1 = resolve_top(&s0);
    assert!(option(&s1, P0, 0).exile.is_empty(), "you may");
    let s1 = option(&s1, P0, 1);
    assert_eq!(s1.exile.len(), 3);
    let shock = exiled(&s1, &SHOCK);
    let forest = exiled(&s1, &FOREST);
    let s1 = act(&s1, GameAction::play_land(P0, forest).build());
    let face = || vec![Target::Player(P1)];
    assert!(cast_from(&s1, P0, shock, face(), Payment::from_pool()).is_ok());
    let later = advance_until(&s1, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let forest = bf(&later, P0, &FOREST);
    assert!(cast_from(&later, P0, shock, face(), Payment::tap(&[forest])).is_err());
    // Combat damage doesn't count.
    let hit = hit_unblocked(&s, thor);
    assert_eq!(hit.player(P1).life, 15);
    assert!(hit.stack.is_empty());
}

#[test]
fn wandas_vision_casts_a_card_on_the_second_spell() {
    let s = with_hand(&[SHOCK, SHOCK, SHOCK])
        .battlefield(P0, &[WANDAS_VISION])
        .library(P0, &[FOREST, HILL_GIANT, MOUNTAIN])
        .build();
    let face = || vec![Target::Player(P1)];
    let s = cast(&s, P0, &SHOCK, face(), Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = cast(&s, P0, &SHOCK, face(), Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "the second spell");
    let s = resolve_top(&s);
    let giant = exiled(&s, &HILL_GIANT);
    assert_eq!(s.exile.len(), 2);
    let no = option(&s, P0, 0);
    assert!(cast_from(&no, P0, giant, vec![], Payment::from_pool()).is_err());
    assert_eq!(exiled(&no, &HILL_GIANT), giant);
    // The free spell is the third: nothing more triggers.
    let s = cast_from(&s, P0, giant, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 3);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = cast(&s, P0, &SHOCK, face(), Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn war_machine_avenging_arsenal_gives_modified_attackers_double_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                WAR_MACHINE_AVENGING_ARSENAL,
                GRIZZLY_BEARS,
                HILL_GIANT,
                SPINED_WURM,
                SAVANNAH_LIONS,
            ],
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .attached(P0, &LEONIN_SCIMITAR, P0, &HILL_GIANT)
        .build();
    let id = |c: &OracleId| bf(&s, P0, c);
    let (me, bears, giant) = (
        id(&WAR_MACHINE_AVENGING_ARSENAL),
        id(&GRIZZLY_BEARS),
        id(&HILL_GIANT),
    );
    let (wurm, lions) = (id(&SPINED_WURM), id(&SAVANNAH_LIONS));
    let s2 = resolve_top(&attack(&s, P0, &[me, bears, giant, wurm], P1));
    assert!(s2.has_keyword(bears, Keyword::DoubleStrike));
    assert!(s2.has_keyword(giant, Keyword::DoubleStrike));
    assert!(!s2.has_keyword(wurm, Keyword::DoubleStrike), "not modified");
    assert!(!s2.has_keyword(me, Keyword::DoubleStrike), "not modified");
    assert!(
        !s2.has_keyword(lions, Keyword::DoubleStrike),
        "not attacking"
    );
    assert!(
        attack(&s, P0, &[bears], P1).stack.is_empty(),
        "only War Machine"
    );
}

#[test]
fn whirlwind_killer_cyclone_stops_a_blocker_when_new_creatures_attack() {
    let s = with_hand(&[WHIRLWIND_KILLER_CYCLONE, RAGING_GOBLIN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SPINED_WURM])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let wurm = bf(&s, P1, &SPINED_WURM);
    let s = play(&s, P0, &WHIRLWIND_KILLER_CYCLONE, vec![]);
    let s = play(&s, P0, &RAGING_GOBLIN, vec![]);
    let me = bf(&s, P0, &WHIRLWIND_KILLER_CYCLONE);
    let goblin = bf(&s, P0, &RAGING_GOBLIN);
    let s = to_declare_attackers(&s);
    let old = attack(&s, P0, &[bears], P1);
    assert!(
        old.pending.is_none() && old.stack.is_empty(),
        "entered this turn"
    );
    let s = attack(&s, P0, &[me, goblin], P1);
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: object_targets(bears),
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, object_targets(giant));
    assert_eq!(s.stack.len(), 1, "once for both");
    let s = to_declare_blockers(&resolve_top(&s));
    assert!(try_declare_blocks(&s, P1, &[(giant, me)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(wurm, me)]).is_ok());
}

#[test]
fn wiccan_young_avenger_lets_you_play_until_your_next_end_step() {
    let s = with_hand(&[SHOCK, GRIZZLY_BEARS])
        .battlefield(P0, &[WICCAN_YOUNG_AVENGER, MOUNTAIN])
        .library(P0, &[OPT, ISLAND, ISLAND])
        .build();
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let opt = exiled(&s, &OPT);
    assert!(cast_from(&s, P0, opt, vec![], Payment::from_pool()).is_ok());
    // Your next end step is this turn's.
    let end = advance_until(&s, |s| s.turn.step == Step::End);
    let end = plenty(Scenario::new(), P0).add_to(&end);
    assert!(cast_from(&end, P0, opt, vec![], Payment::from_pool()).is_err());
}

/// Used at the end of your turn, it lasts through your next turn's main
/// phases.
#[test]
fn wiccan_young_avenger_from_the_opponents_turn() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .turn(2)
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[WICCAN_YOUNG_AVENGER])
        .library(P0, &[ISLAND, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let island = exiled(&s, &ISLAND);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PostcombatMain
    });
    let s = act(&s, GameAction::play_land(P0, island).build());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// The spell countered in response: Loki still takes the creature it
/// targeted (608.2h).
#[test]
fn loki_god_of_lies_after_the_spell_was_countered() {
    let s = with_hand(&[GIANT_GROWTH])
        .battlefield(P0, &[LOKI_GOD_OF_LIES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        object_targets(bears),
        Payment::from_pool(),
    );
    let growth = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        object_targets(growth),
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert_eq!(pt(&s, bears), (2, 2));
}

/// A creature card in a graveyard isn't a creature (109.2); an opponent's
/// spell doesn't count.
#[test]
fn loki_god_of_lies_wants_a_creature_and_your_spell() {
    let s = with_hand(&[REANIMATE])
        .battlefield(P0, &[LOKI_GOD_OF_LIES])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &REANIMATE,
        object_targets(card),
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);

    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .hand(P1, &[GIANT_GROWTH])
        .battlefield(P0, &[LOKI_GOD_OF_LIES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        object_targets(bears),
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

fn quinjet(which: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[QUINJET_TECHNICIAN, MOLLY_HAYES_RUNAWAY])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Colorless, 4)
        .library(P0, &[FOREST])
        .build();
    let id = bf(&s, P0, &QUINJET_TECHNICIAN);
    let s = activate(&s, P0, id, which, vec![], Payment::default()).unwrap();
    assert!(s.object(id).unwrap().tapped);
    assert!(s.stack.is_empty(), "a mana ability");
    s
}

/// {R} for anything; {R}{R} only for power-up abilities.
#[test]
fn quinjet_technician_powers_up() {
    let face = || vec![Target::Player(P1)];
    let up = |s: &GameState| use_ability(s, P0, &MOLLY_HAYES_RUNAWAY, "Power-up", vec![]);
    let one = quinjet(0);
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(try_cast(&one, P0, &SHOCK, face(), Payment::from_pool()).is_ok());
    assert!(up(&one).is_err(), "five mana");

    let two = quinjet(1);
    assert_eq!(two.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(try_cast(&two, P0, &SHOCK, face(), Payment::from_pool()).is_err());
    let s = up(&two).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(plus(&s, bf(&s, P0, &MOLLY_HAYES_RUNAWAY)), 2);
}

/// Another activated ability isn't a power-up ability.
#[test]
fn quinjet_technician_mana_doesnt_pay_other_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[QUINJET_TECHNICIAN, SHE_HULK_JENNIFER_WALTERS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[SHOCK])
        .build();
    let id = bf(&s, P0, &QUINJET_TECHNICIAN);
    let she = bf(&s, P0, &SHE_HULK_JENNIFER_WALTERS);
    let i = ability_index(&s, she, "Sacrifice a land");
    let pay = || sacrificing(bf(&s, P0, &FOREST));
    let one = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert!(activate(&one, P0, she, i, vec![], pay()).is_ok());
    let two = activate(&s, P0, id, 1, vec![], Payment::default()).unwrap();
    assert!(activate(&two, P0, she, i, vec![], pay()).is_err());
}

/// Rule 601.2a: an opponent's hand isn't your hand.
#[test]
fn nico_minoru_runaway_counts_an_opponents_hand() {
    let s = Scenario::new()
        .step(Step::Untap)
        .turn(2)
        .battlefield(P0, &[SEN_TRIPLETS, NICO_MINORU_RUNAWAY, MOUNTAIN])
        .hand(P1, &[SHOCK])
        .library(P0, &[FOREST; 3])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let face = vec![Target::Player(P1)];
    let s = cast_from(&s, P0, shock, face, Payment::tap(&[mountain])).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_stack(&s).player(P1).life, 16);
}

/// The blockers are counted as it resolves: one gone by then isn't blocking.
#[test]
fn she_hulk_wallbreaker_counts_blockers_on_resolution() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHE_HULK_WALLBREAKER, ISLAND])
        .hand(P0, &[UNSUMMON])
        .battlefield(P1, &[HILL_GIANT, SPINED_WURM])
        .build();
    let she = bf(&s, P0, &SHE_HULK_WALLBREAKER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let wurm = bf(&s, P1, &SPINED_WURM);
    let s = to_declare_blockers(&attack(&s, P0, &[she], P1));
    let s = try_declare_blocks(&s, P1, &[(giant, she), (wurm, she)]).unwrap();
    let island = bf(&s, P0, &ISLAND);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        object_targets(giant),
        Payment::tap(&[island]),
    );
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, she), 1);
}

/// A source the opponent controls gets nothing from Thor.
#[test]
fn thor_asgards_avenger_ignores_an_opponents_source() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .hand(P1, &[SHOCK, SHOCK])
        .battlefield(P0, &[THOR_ASGARDS_AVENGER])
        .build();
    let own = play(&s, P1, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(own.player(P1).life, 18);
    let you = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(you.player(P0).life, 18);
}

/// Wanda's Vision is itself the first spell when it's cast first.
#[test]
fn wandas_vision_counts_itself() {
    let s = with_hand(&[WANDAS_VISION, SHOCK])
        .library(P0, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &WANDAS_VISION, vec![]);
    let face = vec![Target::Player(P1)];
    let s = cast(&s, P0, &SHOCK, face, Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    // Lands alone exiled: nothing to cast.
    let s = with_hand(&[WANDAS_VISION, SHOCK])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = play(&s, P0, &WANDAS_VISION, vec![]);
    let face = vec![Target::Player(P1)];
    let s = resolve_stack(&cast(&s, P0, &SHOCK, face, Payment::from_pool()));
    assert!(s.pending.is_none());
    assert_eq!(s.exile.len(), 2);
}

/// Modified himself, War Machine gains it too; an Aura an opponent controls
/// isn't a modification (700.9).
#[test]
fn war_machine_avenging_arsenal_counts_himself_not_an_opponents_aura() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WAR_MACHINE_AVENGING_ARSENAL, GRIZZLY_BEARS])
        .counters(
            P0,
            &WAR_MACHINE_AVENGING_ARSENAL,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .attached(P1, &FURIOUS_STRENGTH, P0, &GRIZZLY_BEARS)
        .build();
    let me = bf(&s, P0, &WAR_MACHINE_AVENGING_ARSENAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&s, P0, &[me, bears], P1));
    assert!(s.has_keyword(me, Keyword::DoubleStrike));
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
}

/// "Attack a player": attacking a planeswalker isn't.
#[test]
fn whirlwind_killer_cyclone_ignores_attacks_on_a_planeswalker() {
    let s = with_hand(&[WHIRLWIND_KILLER_CYCLONE])
        .permanent(P1, test_jace())
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &WHIRLWIND_KILLER_CYCLONE, vec![]);
    let me = bf(&s, P0, &WHIRLWIND_KILLER_CYCLONE);
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let s = to_declare_attackers(&s);
    let at = |target| {
        let attackers = vec![AttackDeclaration {
            attacker: me,
            target,
        }];
        act(&s, GameAction::declare_attackers(P0, attackers).build())
    };
    let walker = at(AttackTarget::Planeswalker(jace));
    assert!(walker.pending.is_none() && walker.stack.is_empty());
    let player = at(AttackTarget::Player(P1));
    assert!(player.pending.is_some() || player.stack.len() == 1);
}

/// Cast during your own end step, it lasts until your next turn's.
#[test]
fn wiccan_young_avenger_in_your_own_end_step() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[WICCAN_YOUNG_AVENGER, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .library(P0, &[ISLAND, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let face = vec![Target::Player(P1)];
    let s = resolve_stack(&cast(&s, P0, &SHOCK, face, Payment::tap(&[mountain])));
    let island = exiled(&s, &ISLAND);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PostcombatMain
    });
    let s = act(&s, GameAction::play_land(P0, island).build());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// "Goad any number of target creatures" for {0}, to goad creatures of
/// either player.
fn goad_provoke(s: &GameState, player: PlayerId, on: &[ObjectId]) -> GameState {
    let card = CardDefinition::instant(OracleId::new("test-provoke"), "Test Provoke", "{0}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::goad(Objects::EachTarget),
    );
    let s = Scenario::new().card_in_hand(player, card).add_to(s);
    let card = s.find_in_hand_named(player, "Test Provoke").unwrap();
    let targets = on.iter().map(|id| Target::Object(*id)).collect();
    resolve_top(&cast_from(&s, player, card, targets, Payment::from_pool()).unwrap())
}

fn goad_treasures(s: &GameState) -> usize {
    s.permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.has_subtype("Treasure"))
        .count()
}

fn goad_game() -> Scenario {
    Scenario::new()
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
}

fn goad_attack_of(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Whenever you attack (however many creatures): goad target creature an
/// opponent controls (rule 701.15a); it can't block this turn.
#[test]
fn puppet_master_goads_a_creature_that_cant_block() {
    let s = goad_game()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PUPPET_MASTER_STRING_PULLER, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let grizzly = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let other = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[cub, grizzly], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    assert_eq!(s.goaders(angel), vec![P0]);
    assert!(s.goaders(other).is_empty());
    let blocks = to_declare_blockers(&s);
    assert!(try_declare_blocks(&blocks, P1, &[(angel, cub)]).is_err());
    let s = try_declare_blocks(&blocks, P1, &[(other, cub)]).unwrap();
    // The goaded Angel has to attack in P1's turn; its damage to you is no
    // damage to an opponent.
    let s = goad_attack_of(&s, P1);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = try_declare_attack(&s, P1, &[angel], P0).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 16);
    assert_eq!(goad_treasures(&s), 0);
}

/// One or more goaded creatures dealing combat damage to an opponent at
/// once make one Treasure (rule 603.2c), whoever goaded them; creatures
/// that aren't goaded make none.
#[test]
fn puppet_master_treasure_for_goaded_creatures_hitting_an_opponent() {
    let position = || {
        goad_game()
            .step(Step::PrecombatMain)
            .battlefield(P0, &[PUPPET_MASTER_STRING_PULLER, BEAR_CUB, GRIZZLY_BEARS])
            .build()
    };
    let hit = |s: &GameState, attackers: &[ObjectId]| {
        let s = attack(&goad_attack_of(s, P0), P0, attackers, P1);
        advance_until(&s, |s| {
            s.turn.step == Step::PostcombatMain && s.priority.is_some()
        })
    };
    let s = position();
    let cub = bf(&s, P0, &BEAR_CUB);
    let grizzly = bf(&s, P0, &GRIZZLY_BEARS);
    let none = hit(&s, &[cub, grizzly]);
    assert_eq!(none.player(P1).life, 16);
    assert_eq!(goad_treasures(&none), 0, "not goaded");

    let s = goad_provoke(&s, P0, &[cub, grizzly]);
    let both = hit(&s, &[cub, grizzly]);
    assert_eq!(both.player(P1).life, 16);
    assert_eq!(goad_treasures(&both), 1, "one for both");
}

// ----- Titania, Proud Pummeler -------------------------------------------------

#[test]
fn titania_proud_pummeler_and_your_other_creatures_have_melee() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TITANIA_PROUD_PUMMELER, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .unknown_library(P1, 3)
        .build();
    let titania = bf(&s, P0, &TITANIA_PROUD_PUMMELER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(titania, Keyword::FirstStrike));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let s = attack(&s, P0, &[titania, bears], P1);
    assert_eq!(s.stack.len(), 2, "one for each attacker, hers once");
    let s = resolve_stack(&s);
    assert_eq!((pt(&s, titania), pt(&s, bears)), ((4, 4), (3, 3)));
    assert_eq!(pt(&s, giant), (3, 3), "didn't attack");
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!((pt(&s, titania), pt(&s, bears)), ((3, 3), (2, 2)));
}

#[test]
fn titania_proud_pummeler_gives_opponents_creatures_nothing() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TITANIA_PROUD_PUMMELER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(attack(&s, P1, &[bears], P0).stack.is_empty());
}
