//! Behaviour tests for the green Commander Masters (CMM) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Composer of Spring: a land card from your hand onto the battlefield
/// tapped; with six or more enchantments, a creature or land card instead.
#[test]
fn composer_of_spring_puts_a_land_or_with_six_enchantments_a_creature() {
    let with = |enchantments: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[COMPOSER_OF_SPRING])
            .battlefield(P0, enchantments)
            .hand(P0, &[HOWLPACK_RESURGENCE, FOREST, CRAW_WURM])
            .build();
        resolve_top(&play(&s, P0, &HOWLPACK_RESURGENCE, vec![]))
    };
    let put = |s: &GameState, card: &OracleId| {
        let objects = vec![s.find_in_hand(P0, card).unwrap()];
        let choice = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        apply(s, choice, &ApplyFlags::NONE)
    };
    // Five, the new one included.
    let five = with(&[HOWLPACK_RESURGENCE; 4]);
    assert!(put(&five, &CRAW_WURM).is_err());
    let s = put(&five, &FOREST).unwrap();
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    // "You may".
    assert_eq!(choose(&five, P0, vec![]).player(P0).hand.len(), 2);
    let six = with(&[HOWLPACK_RESURGENCE; 5]);
    let s = put(&six, &CRAW_WURM).unwrap();
    assert!(s.object(bf(&s, P0, &CRAW_WURM)).unwrap().tapped);
    assert!(put(&six, &FOREST).is_ok());
}

/// For the Ancestors: choose a creature type; any number of cards of that
/// type among the top six go to hand, the rest on the bottom; flashback.
#[test]
fn for_the_ancestors_takes_cards_of_the_chosen_type() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FOR_THE_ANCESTORS])
        .library(
            P0,
            &[
                ELVISH_MYSTIC,
                FOREST,
                GRIZZLY_BEARS,
                LLANOWAR_ELVES,
                SHOCK,
                ISLAND,
                ELVISH_MYSTIC,
                MOUNTAIN,
            ],
        )
        .build();
    let s = name(&play(&s, P0, &FOR_THE_ANCESTORS, vec![]), P0, "Elf");
    let (mystic, llanowar) = (
        find_in_library(&s, P0, &ELVISH_MYSTIC).unwrap(),
        find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap(),
    );
    let bears = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap()],
    };
    assert!(apply(&s, bears, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![mystic, llanowar]);
    assert_eq!(s.player(P0).hand.len(), 2);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 6);
    // The two it didn't look at are on top now.
    assert_eq!(
        s.object(library[0]).unwrap().card.oracle_id.as_ref(),
        Some(&ELVISH_MYSTIC)
    );
    let card = s.find_in_graveyard(P0, &FOR_THE_ANCESTORS).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    let s = choose(&name(&s, P0, "Bear"), P0, vec![]);
    assert_eq!(s.player(P0).library.len(), 6);
    exiled(&s, &FOR_THE_ANCESTORS);
}

fn replicating(instance: usize, times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Replicate { instance, times }],
        ..Payment::from_pool()
    }
}

/// Hatchery Sliver: "Replicate {1}{G}"; "Each Sliver spell you cast has
/// replicate. The replicate cost is equal to its mana cost."
#[test]
fn hatchery_sliver_replicates_slivers() {
    let s = Scenario::new()
        .hand(P0, &[HATCHERY_SLIVER, METALLIC_SLIVER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .build();
    // Its own replicate, twice: three of them, two tokens.
    let s = resolve_stack(&cast(&s, P0, &HATCHERY_SLIVER, vec![], replicating(0, 2)));
    let hatcheries: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Hatchery Sliver")
        .collect();
    assert_eq!(hatcheries.len(), 3);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], replicating(0, 1)).is_err());
    // {1} more for a Metallic Sliver.
    let s = resolve_stack(&cast(&s, P0, &METALLIC_SLIVER, vec![], replicating(0, 1)));
    let metallic = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Metallic Sliver")
        .count();
    assert_eq!(metallic, 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Nyxborn Behemoth: {X} less, X the total mana value of noncreature
/// enchantments you control.
#[test]
fn nyxborn_behemoth_costs_less_for_noncreature_enchantments() {
    let with = |green| {
        let s = Scenario::new()
            .battlefield(P0, &[HOWLPACK_RESURGENCE, COURSER_OF_KRUPHIX])
            .battlefield(P1, &[HOWLPACK_RESURGENCE])
            .hand(P0, &[NYXBORN_BEHEMOTH])
            .mana(P0, ManaType::Green, green)
            .build();
        try_cast(&s, P0, &NYXBORN_BEHEMOTH, vec![], Payment::from_pool())
    };
    assert!(with(9).is_ok());
    assert!(with(8).is_err());
}

/// Nyxborn Behemoth: "{1}{G}, Sacrifice another enchantment: This creature
/// gains indestructible until end of turn."
#[test]
fn nyxborn_behemoth_gains_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[NYXBORN_BEHEMOTH, HOWLPACK_RESURGENCE])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P1, 2)
        .build();
    let it = bf(&s, P0, &NYXBORN_BEHEMOTH);
    let i = ability_index(&s, it, "Sacrifice another");
    assert!(activate(&s, P0, it, i, vec![], sacrificing(it)).is_err());
    let other = sacrificing(bf(&s, P0, &HOWLPACK_RESURGENCE));
    let s = resolve_top(&activate(&s, P0, it, i, vec![], other).unwrap());
    assert!(s.has_keyword(it, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(it, Keyword::Indestructible));
}

// ----- Yedora, Grave Gardener --------------------------------------------

/// Yedora: another nontoken creature of yours that dies may come back as a
/// face-down Forest land with "{T}: Add {G}" and nothing else; its morph
/// cost turns it up, a creature again. Declined, it stays dead.
#[test]
fn yedora_buries_a_creature_as_a_forest() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[YEDORA_GRAVE_GARDENER, BATTERING_CRAGHORN])
        .hand(P0, &[MURDER])
        .build();
    let goat = Target::Object(bf(&s, P0, &BATTERING_CRAGHORN));
    let asked = resolve_top(&play(&s, P0, &MURDER, vec![goat]));
    let no = option(&asked, P0, 0);
    assert!(no.find_in_graveyard(P0, &BATTERING_CRAGHORN).is_some());

    let s = option(&asked, P0, 1);
    assert!(s.find_in_graveyard(P0, &BATTERING_CRAGHORN).is_none());
    let forest = *s.battlefield.last().unwrap();
    let c = s.characteristics(forest).unwrap();
    assert_eq!(c.types, [CardType::Land]);
    assert_eq!(c.subtypes, ["Forest"]);
    assert!(c.name.is_empty() && c.colors.is_empty() && c.supertypes.is_empty());
    assert_eq!(s.ability_list(forest).len(), 1);
    assert!(s.object(forest).unwrap().face_down);
    // Not a creature, so no summoning sickness: it taps for {G}.
    let before = s.player(P0).mana_pool.total();
    let tapped = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), before + 1);

    let up = GameAction::turn_face_up(P0, forest)
        .payment(Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::from_pool()
        })
        .build();
    let s = act(&s, up);
    assert_eq!(bf(&s, P0, &BATTERING_CRAGHORN), forest);
    let c = s.characteristics(forest).unwrap();
    assert_eq!(c.types, [CardType::Creature]);
    assert_eq!(pt(&s, forest), (3, 1));
    assert!(s.has_keyword(forest, Keyword::FirstStrike));
}

/// Yedora sees neither a token nor an opponent's creature die, nor itself.
#[test]
fn yedora_ignores_tokens_opponents_and_itself() {
    for (yours, card) in [(false, &BATTERING_CRAGHORN), (true, &YEDORA_GRAVE_GARDENER)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[YEDORA_GRAVE_GARDENER])
            .battlefield(P1, &[BATTERING_CRAGHORN])
            .hand(P0, &[MURDER])
            .build();
        let player = if yours { P0 } else { P1 };
        let target = Target::Object(bf(&s, player, card));
        let s = play(&s, P0, &MURDER, vec![target]);
        assert!(s.find_in_graveyard(player, card).is_some());
        assert!(s.stack.is_empty() && s.pending.is_none());
    }
}
