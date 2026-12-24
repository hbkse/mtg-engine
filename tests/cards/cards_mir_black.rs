//! Behaviour tests for the black Mirage (MIR) cards: each test puts the card
//! in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Tainted Specter: the player puts a card from hand on top of their
/// library, or discards one, and then each creature and player is dealt 1.
/// With an empty hand neither happens. Only as a sorcery.
#[test]
fn tainted_specter_discards_unless_a_card_goes_on_top() {
    let position = |hand: &[OracleId]| {
        pool_for(Scenario::new(), P0, "{1}{B}{B}")
            .battlefield(P0, &[TAINTED_SPECTER])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .hand(P1, hand)
            .library(P1, &[FOREST])
            .build()
    };
    let go = |s: &GameState| {
        let specter = s.find_on_battlefield(P0, &TAINTED_SPECTER).unwrap();
        let i = ability_index(s, specter, "discards a card");
        resolve_top(
            &activate(
                s,
                P0,
                specter,
                i,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let s = go(&position(&[SHOCK, HILL_GIANT]));
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let kept = choose(&option(&s, P1, 0), P1, vec![shock]);
    assert_eq!(
        kept.object(kept.player(P1).library[0]).unwrap().card.name,
        "Shock"
    );
    assert_eq!(kept.player(P1).hand.len(), 1);
    assert_eq!(kept.player(P0).life, 20);
    let s = option(&s, P1, 1);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = act(&choose(&s, P1, vec![shock]), GameAction::pass(P0));
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(s.find_on_battlefield(P0, &TAINTED_SPECTER).is_some());
    let s = go(&position(&[]));
    assert_eq!((s.pending.is_none(), s.player(P0).life), (true, 20));
}

/// Tombstone Stairwell: each upkeep each player gets a hasty 2/2 for each
/// creature card in their graveyard; at the end step, and as it leaves,
/// those tokens are destroyed, and nothing else is.
#[test]
fn tombstone_stairwell_raises_and_destroys_tombspawn() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[TOMBSTONE_STAIRWELL, SWAMP, SWAMP, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, SHOCK])
        .graveyard(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let spawn = |s: &GameState, p| {
        s.permanents_controlled_by(p)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Tombspawn")
            .collect::<Vec<_>>()
    };
    let s = advance_until(&s, |s| s.turn.number == 3 && s.stack.len() == 2);
    let lands: Vec<ObjectId> = s.permanents_controlled_by(P0)[1..3].to_vec();
    let mut paid = s.clone();
    while !paid.stack.is_empty() {
        paid = resolve_top(&paid);
        if paid.pending.is_some() {
            paid = pay(&paid, P0, Some(Payment::tap(&lands)));
        }
    }
    assert_eq!((spawn(&paid, P0).len(), spawn(&paid, P1).len()), (1, 2));
    let token = spawn(&paid, P0)[0];
    assert!(paid.has_keyword(token, Keyword::Haste));
    assert_eq!(
        (paid.power(token), paid.toughness(token)),
        (Some(2), Some(2))
    );
    let end = advance_until(&paid, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let end = resolve_stack(&end);
    assert!(spawn(&end, P0).is_empty() && spawn(&end, P1).is_empty());
    assert!(end.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Kaervek's Hex: 1 to nonblack creatures, 1 more to green ones, black ones
/// that aren't green untouched.
#[test]
fn kaerveks_hex_hits_green_twice() {
    let s = pool_for(Scenario::new(), P0, "{3}{B}")
        .hand(P0, &[KAERVEKS_HEX])
        .battlefield(P1, &[HILL_GIANT, GIANT_SPIDER, SENGIR_VAMPIRE])
        .build();
    let ids = s.permanents_controlled_by(P1);
    let s = resolve_top(&cast(&s, P0, &KAERVEKS_HEX, vec![], Payment::from_pool()));
    let damage: Vec<i32> = ids.iter().map(|id| s.object(*id).unwrap().damage).collect();
    assert_eq!(damage, [1, 2, 0]);
}

/// Reign of Terror: every creature of one of the two colors, 2 life each.
#[test]
fn reign_of_terror_costs_two_life_a_death() {
    let s = pool_for(Scenario::new(), P0, "{3}{B}{B}")
        .hand(P0, &[REIGN_OF_TERROR])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REIGN_OF_TERROR,
        vec![],
        Payment::from_pool(),
    ));
    let green = option(&s, P0, 0);
    assert_eq!(green.player(P0).life, 16);
    assert_eq!(green.permanents_controlled_by(P1).len(), 1);
    let white = option(&s, P0, 1);
    assert_eq!(white.player(P0).life, 18);
    assert!(white.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

/// Shallow Grave: the top creature card, hasty, exiled at the end step.
#[test]
fn shallow_grave_lends_the_top_creature() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}")
        .hand(P0, &[SHALLOW_GRAVE])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, SHOCK])
        .build();
    let s = resolve_top(&cast(&s, P0, &SHALLOW_GRAVE, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.object(bears).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Forsaken Wastes: no life gained, 1 lost each upkeep, and 5 by whoever
/// targets it with a spell.
#[test]
fn forsaken_wastes_drains_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[FORSAKEN_WASTES])
        .hand(P0, &[DISENCHANT, HEALING_SALVE])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wastes = s.find_on_battlefield(P0, &FORSAKEN_WASTES).unwrap();
    let aimed = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(wastes)],
        Payment::from_pool(),
    );
    assert_eq!(aimed.stack.len(), 2);
    let aimed = resolve_stack(&aimed);
    assert_eq!((aimed.player(P0).life, aimed.player(P1).life), (15, 20));
    let healed = cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    );
    assert_eq!(resolve_top(&healed).player(P0).life, 20);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

/// Urborg Panther and Wall of Corpses: sacrificed for the cost, they still
/// destroy the creature that was blocking, or being blocked by, them.
#[test]
fn panther_and_wall_take_their_opponent_along() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[URBORG_PANTHER, SWAMP])
        .battlefield(P1, &[WALL_OF_CORPSES, SWAMP, HILL_GIANT])
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (panther, mine) = (find(P0, &URBORG_PANTHER), find(P0, &SWAMP));
    let (wall, theirs) = (find(P1, &WALL_OF_CORPSES), find(P1, &SWAMP));
    let giant = find(P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[panther], P1));
    let s = block(&s, P1, wall, panther);
    let i = ability_index(&s, panther, "Destroy target creature blocking");
    let bite = |target| {
        activate(
            &s,
            P0,
            panther,
            i,
            vec![Target::Object(target)],
            Payment::tap(&[mine]),
        )
    };
    assert!(bite(giant).is_err());
    let bitten = resolve_top(&bite(wall).unwrap());
    assert!(bitten.object(panther).is_none() && bitten.object(wall).is_none());
    let i = ability_index(&s, wall, "Destroy target creature this creature");
    let s = act(&s, GameAction::pass(P0));
    let crushed = activate(
        &s,
        P1,
        wall,
        i,
        vec![Target::Object(panther)],
        Payment::tap(&[theirs]),
    )
    .unwrap();
    assert!(resolve_top(&crushed).object(panther).is_none());
}
