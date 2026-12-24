//! Behaviour tests for the black Odyssey (ODY) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Braids: the player whose upkeep it is chooses; an enchantment won't do.
#[test]
fn braids_takes_from_each_player_in_turn() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[BRAIDS_CABAL_MINION])
        .battlefield(P1, &[ISLAND, WIND_DRAKE, STANDSTILL])
        .unknown_library(P1, 3)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        player: P1,
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P1, vec![island]);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
}

/// Cursed Monstrosity: sacrificed unless a land card is discarded.
#[test]
fn cursed_monstrosity_wants_a_land_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSED_MONSTROSITY])
        .hand(P0, &[GIANT_GROWTH, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let it = s.find_on_battlefield(P0, &CURSED_MONSTROSITY).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = cast(&s, P0, &GIANT_GROWTH, vec![obj(it)], Payment::from_pool());
    let s = choose(&resolve_top(&s), P0, vec![forest]);
    assert_eq!(resolve_top(&s).power(it), Some(7));
}

/// Decaying Soil's ruling: the creature that brings the graveyard to seven
/// doesn't trigger it; the next one does.
#[test]
fn decaying_soil_looks_back_for_threshold() {
    let with = |cards: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[DECAYING_SOIL, GRIZZLY_BEARS])
            .graveyard(P0, &vec![FOREST; cards])
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 4)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &MURDER,
            vec![obj(bears)],
            Payment::from_pool(),
        ))
    };
    assert!(with(6).stack.is_empty());
    let s = resolve_top(&with(7));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Ghastly Demise doesn't count itself; the toughness is judged as it
/// resolves.
#[test]
fn ghastly_demise_compares_toughness_to_the_graveyard() {
    for (cards, dies) in [(2, false), (3, true)] {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[GHASTLY_DEMISE])
            .graveyard(P0, &vec![FOREST; cards])
            .mana(P0, ManaType::Black, 1)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GHASTLY_DEMISE,
            vec![obj(giant)],
            Payment::from_pool(),
        ));
        assert_eq!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), dies);
    }
}

/// Gravestorm: the opponent may exile a card; if they don't, or can't, you
/// may draw.
#[test]
fn gravestorm_draws_unless_they_exile_a_card() {
    let upkeep = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[GRAVESTORM])
            .graveyard(P1, graveyard)
            .unknown_library(P0, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.pending.is_some() || s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            _ => s,
        };
        resolve_top(&s)
    };
    let s = upkeep(&[]);
    assert_eq!(option(&s, P0, 1).player(P0).hand.len(), 1);
    let s = upkeep(&[SHOCK]);
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = choose(&option(&s, P1, 0), P1, vec![shock]);
    assert!(s.pending.is_none() && s.player(P1).graveyard.is_empty());
}

/// Hint of Insanity: every copy of a doubled nonland card goes, lands and
/// singles stay.
#[test]
fn hint_of_insanity_takes_the_doubled_cards() {
    let s = Scenario::new()
        .hand(P0, &[HINT_OF_INSANITY])
        .hand(P1, &[SHOCK, SHOCK, OPT, FOREST, FOREST])
        .graveyard(P1, &[OPT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HINT_OF_INSANITY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(s.find_in_hand(P1, &OPT).is_some() && s.find_in_hand(P1, &SHOCK).is_none());
}

/// Last Rites: as many nonland cards as you discarded.
#[test]
fn last_rites_takes_a_card_for_each_discarded() {
    let s = Scenario::new()
        .hand(P0, &[LAST_RITES, FOREST, SHOCK])
        .hand(P1, &[OPT, PONDER, MURDER, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mine = [
        s.find_in_hand(P0, &FOREST).unwrap(),
        s.find_in_hand(P0, &SHOCK).unwrap(),
    ];
    let theirs = [
        s.find_in_hand(P1, &OPT).unwrap(),
        s.find_in_hand(P1, &MURDER).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAST_RITES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&choose(&s, P0, mine.to_vec()), P0, theirs.to_vec());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_hand(P1, &PONDER).is_some());
}

/// Nefarious Lich: damage exiles cards, more than there are loses the game;
/// life gained becomes cards.
#[test]
fn nefarious_lich_turns_damage_and_life_into_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[NEFARIOUS_LICH])
        .permanent(P0, discarder())
        .hand(P0, &[SHOCK, LIGHTNING_BOLT, FOREST])
        .graveyard(P0, &[OPT, OPT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let burn = |s: &GameState, c: &OracleId| {
        resolve_top(&cast(
            s,
            P0,
            c,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ))
    };
    let shocked = burn(&s, &SHOCK);
    assert_eq!(shocked.player(P0).life, 20);
    assert_eq!(exiled_owned_by(&shocked, P0).len(), 2);
    let bolted = burn(&s, &LIGHTNING_BOLT);
    assert!(!bolted.player(P0).in_game(), "three damage, two cards");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = discard_for_life(&s, forest);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (20, 3));
}

/// Nefarious Lich leaving loses the game.
#[test]
fn nefarious_lich_leaving_loses_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &[NEFARIOUS_LICH])
        .hand(P0, &[NATURALIZE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let lich = s.find_on_battlefield(P0, &NEFARIOUS_LICH).unwrap();
    let s = cast(&s, P0, &NATURALIZE, vec![obj(lich)], Payment::from_pool());
    assert!(!resolve_stack(&s).player(P0).in_game());
}

/// Painbringer: -1/-1 for each card exiled as the cost.
#[test]
fn painbringer_counts_what_it_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[PAINBRINGER])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SHOCK, OPT, FOREST])
        .build();
    let it = s.find_on_battlefield(P0, &PAINBRINGER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let two = s.player(P0).graveyard[..2].to_vec();
    let paid = Payment {
        additional: two.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, it, 0, vec![obj(giant)], paid).unwrap());
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
}

/// Skeletal Scrying: exactly X cards exiled.
#[test]
fn skeletal_scrying_exiles_exactly_x() {
    let s = Scenario::new()
        .hand(P0, &[SKELETAL_SCRYING])
        .graveyard(P0, &[SHOCK, OPT, FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_hand(P0, &SKELETAL_SCRYING).unwrap();
    let go = |n: usize| {
        let additional = s.player(P0).graveyard[..n]
            .iter()
            .map(|c| AdditionalCost::Exile(*c))
            .collect();
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment {
                    additional,
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(1).is_err() && go(3).is_err());
    let s = resolve_top(&go(2).unwrap());
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (18, 2));
}

/// Tainted Pact: cards go into exile until one is kept or a name repeats.
#[test]
fn tainted_pact_stops_at_a_card_or_a_repeated_name() {
    let s = Scenario::new()
        .hand(P0, &[TAINTED_PACT])
        .library(P0, &[SHOCK, OPT, SHOCK, PONDER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TAINTED_PACT, vec![], Payment::from_pool()));
    let second = option(&s, P0, 0);
    let kept = option(&second, P0, 1);
    assert!(kept.find_in_hand(P0, &OPT).is_some() && kept.pending.is_none());
    assert_eq!(exiled_owned_by(&kept, P0).len(), 1);
    let repeated = option(&second, P0, 0);
    assert!(repeated.pending.is_none(), "{:?}", repeated.pending);
    assert_eq!(exiled_owned_by(&repeated, P0).len(), 3);
    assert_eq!(repeated.player(P0).library.len(), 1);
}

/// Tainted Pact ends with the library.
#[test]
fn tainted_pact_ends_with_the_library() {
    let s = Scenario::new()
        .hand(P0, &[TAINTED_PACT])
        .library(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TAINTED_PACT, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Tombfire: only the cards with flashback.
#[test]
fn tombfire_exiles_the_flashback_cards() {
    let s = Scenario::new()
        .hand(P0, &[TOMBFIRE])
        .graveyard(P1, &[FIREBOLT, SHOCK, COFFIN_PURGE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOMBFIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// Traveling Plague: the dead creature's controller gets the Aura back and
/// chooses its next creature.
#[test]
fn traveling_plague_returns_under_the_creatures_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &TRAVELING_PLAGUE, P1, &GRIZZLY_BEARS)
        .counters(
            P0,
            &TRAVELING_PLAGUE,
            CounterKind::Named("plague".into()),
            1,
        )
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    assert_eq!(s.toughness(bears), Some(1));
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(
        matches!(
            s.pending,
            Some(Decision::ChooseEnchanted { player: P1, .. })
        ),
        "{:?}",
        s.pending
    );
    let s = choose(&s, P1, vec![air]);
    let aura = s.find_on_battlefield(P1, &TRAVELING_PLAGUE).unwrap();
    assert_eq!(s.object(aura).unwrap().owner, P0);
    assert_eq!(s.power(air), Some(4), "no counters on the new one");
}

/// Zombie Cannibal: "that player" is the one damaged.
#[test]
fn zombie_cannibal_eats_from_the_damaged_players_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOMBIE_CANNIBAL])
        .graveyard(P0, &[OPT])
        .graveyard(P1, &[SHOCK])
        .build();
    let it = s.find_on_battlefield(P0, &ZOMBIE_CANNIBAL).unwrap();
    let mine = s.find_in_graveyard(P0, &OPT).unwrap();
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[it], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(mine)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, vec![obj(theirs)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.player(P1).graveyard.is_empty());
}
