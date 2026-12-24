//! New Capenna Commander, red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn treasure_count(s: &GameState) -> usize {
    named(s, P0, "Treasure Token")
}

/// Audacious Swap: the owner exiles their new top card: a land they put
/// onto the battlefield, anything else they may cast free.
#[test]
fn audacious_swap_trades_a_permanent_for_the_top_card() {
    // An otherwise empty library, so the top card is the permanent itself.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[HILL_GIANT, FOREST, GLORIOUS_ANTHEM])
        .hand(P0, &[AUDACIOUS_SWAP])
        .build();
    let on = |c: &OracleId| {
        let targets = vec![Target::Object(bf(&s, P1, c))];
        try_cast(&s, P0, &AUDACIOUS_SWAP, targets, Payment::from_pool())
    };
    assert!(on(&GLORIOUS_ANTHEM).is_err());
    let land = resolve_top(&on(&FOREST).unwrap());
    assert!(land.pending.is_none());
    assert_ne!(bf(&land, P1, &FOREST), bf(&s, P1, &FOREST));

    let asked = resolve_top(&on(&HILL_GIANT).unwrap());
    let giant = exiled(&asked, &HILL_GIANT);
    let declined = option(&asked, P1, 0);
    exiled(&declined, &HILL_GIANT);
    let cast = cast_from(&asked, P1, giant, vec![], free()).unwrap();
    bf(&resolve_stack(&cast), P1, &HILL_GIANT);
}

/// Determined Iteration: the populated token has haste and is sacrificed at
/// the next end step; the original isn't.
#[test]
fn determined_iteration_populates_for_the_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DETERMINED_ITERATION])
        .hand(P0, &[RAISE_THE_ALARM])
        .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let old = s.permanents_controlled_by(P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![*old.last().unwrap()]);
    }
    let new: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| !old.contains(id))
        .collect();
    assert_eq!(new.len(), 1);
    assert!(s.has_keyword(new[0], Keyword::Haste));
    assert_eq!(named(&s, P0, "Soldier Token"), 3);
    let s = through_end_step(&s);
    assert_eq!(named(&s, P0, "Soldier Token"), 2);
    assert!(!s.battlefield.contains(&new[0]));
}

/// Indulge gives each attacker a Citizen attacking beside it; Excess then
/// counts every creature that connected, even one that's gone.
#[test]
fn indulge_and_excess_pay_for_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[INDULGE_EXCESS, SHOCK])
        .build();
    let (bears, flier) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &ORNITHOPTER));
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand(P0, &INDULGE_EXCESS).unwrap();
    let half = |card, half, lands: &[ObjectId]| {
        GameAction::cast(P0, card)
            .half(half)
            .payment(Payment::tap(lands))
            .build()
    };
    let s = resolve_top(&act(&s, half(card, SplitHalf::Left, &lands[..3])));
    let s = attack(&to_declare_attackers(&s), P0, &[bears, flier], P1);
    let s = resolve_stack(&s);
    assert_eq!(named(&s, P0, "Citizen Token"), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::tap(&lands[3..4]),
    );
    let s = resolve_top(&shock);
    let card = s.find_in_graveyard(P0, &INDULGE_EXCESS).unwrap();
    let s = resolve_top(&act(&s, half(card, SplitHalf::Right, &lands[4..6])));
    assert_eq!(
        treasure_count(&s),
        3,
        "Bears and two Citizens; 0 power deals none"
    );
    exiled(&s, &INDULGE_EXCESS);
}

/// Industrial Advancement: as many cards as the sacrificed creature's mana
/// value, one creature card among them onto the battlefield.
#[test]
fn industrial_advancement_digs_by_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[INDUSTRIAL_ADVANCEMENT, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST, SHOCK, ISLAND, SERRA_ANGEL, SWAMP])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = through_end_step(&s);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.pending.is_none());
    assert_eq!(declined.player(P0).library.len(), 5);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let four = choose(&choose(&s, P0, vec![giant]), P0, vec![angel]);
    bf(&four, P0, &SERRA_ANGEL);
    assert_eq!(four.player(P0).library.len(), 4);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    assert_eq!(four.player(P0).library[0], swamp, "the rest go under it");
    // Two cards: no creature card to take.
    let mut two = choose(&s, P0, vec![bears]);
    if two.pending.is_some() {
        two = choose(&two, P0, vec![]);
    }
    assert!(two.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// Mezzio Mugger: the top card of each library, yours to play this turn
/// with mana of any color.
#[test]
fn mezzio_mugger_plays_both_top_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[MEZZIO_MUGGER, MOUNTAIN, MOUNTAIN])
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[GRIZZLY_BEARS, ISLAND, ISLAND])
        .build();
    let mugger = bf(&s, P0, &MEZZIO_MUGGER);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[mugger], P1));
    let (forest, bears) = (exiled(&s, &FOREST), exiled(&s, &GRIZZLY_BEARS));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s2 = act(&s, GameAction::play_land(P0, forest).build());
    bf(&s2, P0, &FOREST);
    let paid = Payment::tap(&mountains);
    let s2 = resolve_top(&cast_from(&s2, P0, bears, vec![], paid.clone()).unwrap());
    bf(&s2, P0, &GRIZZLY_BEARS);
    let next = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(
        cast_from(&next, P0, bears, vec![], paid).is_err(),
        "this turn"
    );
}

/// Rain of Riches: only the first spell each turn paid with Treasure mana
/// has cascade; one paid without doesn't use it up.
#[test]
fn rain_of_riches_gives_the_first_treasure_spell_cascade() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}{R}")
        .battlefield(P0, &[MOUNTAIN, FOREST, FOREST])
        .hand(
            P0,
            &[RAIN_OF_RICHES, GRIZZLY_BEARS, GRIZZLY_BEARS, SOL_RING],
        )
        .library(P0, &[FOREST, ORNITHOPTER, FOREST, FOREST])
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_stack(&play(&s, P0, &RAIN_OF_RICHES, vec![]));
    assert_eq!(treasure_count(&s), 2);
    let treasures: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    let bears = |s: &GameState, i: usize| {
        let payment = Payment {
            mana_sources: vec![
                ManaSource::new(treasures[i], 0, Some(ManaType::Green)),
                ManaSource::new(forests[i], 0, None),
            ],
            ..Payment::default()
        };
        cast(s, P0, &GRIZZLY_BEARS, vec![], payment)
    };
    let plain = cast(&s, P0, &SOL_RING, vec![], Payment::tap(&[mountain]));
    assert_eq!(plain.stack.len(), 1, "no Treasure mana");
    let first = bears(&resolve_top(&plain), 0);
    assert_eq!(first.stack.len(), 2, "cascade");
    let hit = resolve_top(&first);
    let id = exiled(&hit, &ORNITHOPTER);
    let s = resolve_stack(&cast_from(&hit, P0, id, vec![], free()).unwrap());
    bf(&s, P0, &ORNITHOPTER);
    assert_eq!(bears(&s, 1).stack.len(), 1, "only the first");
}

/// Rose Room Treasurer: two Treasures, then a payment of {X} for X damage.
#[test]
fn rose_room_treasurer_pays_out_twice_then_takes_x() {
    let mut s = Scenario::new()
        .battlefield(P0, &[ROSE_ROOM_TREASURER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ORNITHOPTER; 3])
        .build();
    for treasures in [1, 2] {
        s = resolve_stack(&play(&s, P0, &ORNITHOPTER, vec![]));
        assert_eq!(treasure_count(&s), treasures);
    }
    let s = resolve_top(&play(&s, P0, &ORNITHOPTER, vec![]));
    assert_eq!(treasure_count(&s), 2);
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    // X is the mana paid.
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
}

/// Seize the Spotlight: fame lends you a creature of your choice, untapped
/// with haste; fortune gives a card and a Treasure.
#[test]
fn seize_the_spotlight_takes_fame_or_fortune() {
    let s = plenty(Scenario::new(), P0)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SEIZE_THE_SPOTLIGHT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &SEIZE_THE_SPOTLIGHT, vec![]);
    let fame = choose(&option(&s, P1, 0), P0, vec![giant]);
    let taken = fame.object(giant).unwrap();
    assert!(taken.controller == P0 && !taken.tapped);
    assert!(fame.has_keyword(giant, Keyword::Haste));
    let later = advance_until(&fame, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(later.object(giant).unwrap().controller, P1);
    let fortune = option(&s, P1, 1);
    assert_eq!(fortune.player(P0).hand.len(), 1);
    assert_eq!(treasure_count(&fortune), 1);
    assert_eq!(fortune.object(giant).unwrap().controller, P1);
}

/// Spiteful Repossession: damage and Treasures by how many more lands the
/// opponent controls; nothing if they don't control more.
#[test]
fn spiteful_repossession_charges_for_extra_lands() {
    for (mine, theirs, n) in [(1, 4, 3), (2, 2, 0), (3, 1, 0)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &vec![MOUNTAIN; mine])
            .battlefield(P1, &vec![FOREST; theirs])
            .hand(P0, &[SPITEFUL_REPOSSESSION])
            .build();
        let s = play(&s, P0, &SPITEFUL_REPOSSESSION, vec![]);
        assert_eq!(s.player(P1).life, 20 - n);
        assert_eq!(treasure_count(&s), n as usize);
    }
}

/// Turf War: a counter on a land of each player; a creature that connects
/// takes a contested land of the damaged player, untapped, for its
/// controller.
#[test]
fn turf_war_lands_change_hands_with_combat_damage() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[FOREST, ISLAND])
        .hand(P0, &[TURF_WAR])
        .build();
    let (mine, theirs) = (bf(&s, P0, &MOUNTAIN), bf(&s, P1, &FOREST));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &TURF_WAR, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(mine), Target::Object(theirs)]);
    let s = resolve_top(&s);
    let contested = CounterKind::Named("contested".into());
    for land in [mine, theirs] {
        assert_eq!(s.object(land).unwrap().counter(&contested), 1);
    }
    let s = resolve_stack(&hit_unblocked(&s, bears));
    let land = s.object(theirs).unwrap();
    assert!(land.controller == P0 && !land.tapped);
    let island = bf(&s, P1, &ISLAND);
    assert!(s.object(island).unwrap().tapped);
}

/// Turf War: an opponent with no land leaves you your own target.
#[test]
fn turf_war_without_an_opposing_land() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[TURF_WAR])
        .build();
    let mine = bf(&s, P0, &MOUNTAIN);
    let mut s = play(&s, P0, &TURF_WAR, vec![]);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Object(mine), Target::Unchosen]);
    }
    let s = resolve_stack(&s);
    let contested = CounterKind::Named("contested".into());
    assert_eq!(s.object(mine).unwrap().counter(&contested), 1);
}

/// Spellbinding Soprano: instants and sorceries cost {1} less for the turn it
/// attacks; encore copies it from the graveyard.
#[test]
fn spellbinding_soprano_discounts_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SPELLBINDING_SOPRANO, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION, STORM_CROW])
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &SPELLBINDING_SOPRANO)], P1));
    let main = |s: &GameState, n: u32| {
        advance_until(s, |s| {
            s.turn.number == n && s.turn.step == Step::PostcombatMain
        })
    };
    let buys = |s: &GameState, c: &OracleId, n: usize| {
        try_cast(s, P0, c, vec![], Payment::tap(&islands[..n])).is_ok()
    };
    let now = main(&s, 1);
    assert!(buys(&now, &DIVINATION, 2));
    assert!(!buys(&now, &STORM_CROW, 1));
    assert!(!buys(&main(&now, 3), &DIVINATION, 2));

    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[SPELLBINDING_SOPRANO])
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &SPELLBINDING_SOPRANO,
        "Encore",
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Spellbinding Soprano"), 1);
}
