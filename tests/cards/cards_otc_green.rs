//! Behaviour tests for the green Outlaws of Thunder Junction Commander (OTC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn is_desert(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id).unwrap().has_subtype("Desert")
}

/// Dune Chanter: your lands on the battlefield and your land cards elsewhere
/// are Deserts too; an opponent's aren't, nor are your other cards.
#[test]
fn dune_chanter_makes_your_lands_deserts_everywhere() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNE_CHANTER, FOREST])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[ISLAND, SHOCK])
        .library(P0, &[SWAMP])
        .graveyard(P0, &[PLAINS])
        .graveyard(P1, &[PLAINS])
        .exile(P0, &[MOUNTAIN])
        .build();
    let forest = bf(&s, P0, &FOREST);
    for id in [
        forest,
        s.find_in_hand(P0, &ISLAND).unwrap(),
        find_in_library(&s, P0, &SWAMP).unwrap(),
        s.find_in_graveyard(P0, &PLAINS).unwrap(),
        exiled(&s, &MOUNTAIN),
    ] {
        assert!(is_desert(&s, id));
    }
    assert!(s.characteristics(forest).unwrap().has_subtype("Forest"));
    for id in [
        bf(&s, P1, &FOREST),
        s.find_in_graveyard(P1, &PLAINS).unwrap(),
        s.find_in_hand(P0, &SHOCK).unwrap(),
        bf(&s, P0, &DUNE_CHANTER),
    ] {
        assert!(!is_desert(&s, id));
    }
    assert!(s.has_keyword(bf(&s, P0, &DUNE_CHANTER), Keyword::Reach));
}

/// "Lands you control have '{T}: Add one mana of any color.'"
#[test]
fn dune_chanter_gives_your_lands_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNE_CHANTER, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let theirs = bf(&s, P1, &FOREST);
    let abilities = s.abilities_of(forest).len();
    assert_eq!(abilities, s.abilities_of(theirs).len() + 1);
    let s = activate_for_mana(
        &s,
        P0,
        forest,
        abilities - 1,
        Payment::default(),
        ManaType::Blue,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// "{T}: Mill two cards. You gain 1 life for each land card milled this way."
#[test]
fn dune_chanter_gains_life_for_milled_lands() {
    for (top, life) in [
        ([FOREST, SWAMP], 22),
        ([FOREST, SHOCK], 21),
        ([SHOCK, OPT], 20),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[DUNE_CHANTER])
            .library(P0, &top)
            .graveyard(P0, &[ISLAND])
            .build();
        let s = resolve_top(&use_ability(&s, P0, &DUNE_CHANTER, "Mill", vec![]).unwrap());
        assert_eq!(s.player(P0).life, life);
        assert_eq!(s.player(P0).graveyard.len(), 3);
    }
}

/// Rumbleweed costs {1} less for each land card in your graveyard only; its
/// colored mana isn't reduced, and its mana value stays 11 (the ruling).
#[test]
fn rumbleweed_costs_less_for_lands_in_your_graveyard() {
    let cast_with = |lands: usize, green: u32| {
        let s = Scenario::new()
            .hand(P0, &[RUMBLEWEED])
            .graveyard(P0, &vec![FOREST; lands])
            .graveyard(P0, &[SHOCK])
            .graveyard(P1, &[FOREST])
            .mana(P0, ManaType::Green, green)
            .build();
        try_cast(&s, P0, &RUMBLEWEED, vec![], Payment::from_pool())
    };
    assert!(cast_with(4, 6).is_err());
    let s = cast_with(4, 7).unwrap();
    let spell = s.characteristics(spell_at(&s, 0)).unwrap();
    assert_eq!(spell.mana_value(), 11);
    assert!(cast_with(12, 1).is_ok());
    assert!(cast_with(12, 0).is_err());
}

/// Only creatures you control as its trigger resolves get +3/+3 and trample.
#[test]
fn rumbleweed_pumps_your_other_creatures_there_as_it_resolves() {
    let s = Scenario::new()
        .hand(P0, &[RUMBLEWEED, MEMNITE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[FOREST; 10])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P1, 2)
        .build();
    let s = resolve_top(&play(&s, P0, &RUMBLEWEED, vec![]));
    let weed = bf(&s, P0, &RUMBLEWEED);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(pt(&s, weed), (8, 8));
    for k in [Keyword::Reach, Keyword::Vigilance, Keyword::Trample] {
        assert!(s.has_keyword(weed, k));
    }
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    let s = play(&s, P0, &MEMNITE, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &MEMNITE)), (1, 1));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, bears), (2, 2));
    assert!(!s.has_keyword(bears, Keyword::Trample));
}

/// Savvy Trader exiles a permanent card from your graveyard, and you may play
/// it for as long as it remains exiled, casting it for {1} less.
#[test]
fn savvy_trader_lets_you_play_the_exiled_card_for_less() {
    let s = Scenario::new()
        .hand(P0, &[SAVVY_TRADER, HILL_GIANT])
        .graveyard(P0, &[HILL_GIANT, SHOCK])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = play(&s, P0, &SAVVY_TRADER, vec![]);
    for bad in [
        s.find_in_graveyard(P0, &SHOCK).unwrap(),
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap(),
    ] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let card = exiled(&s, &HILL_GIANT);
    let s = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
    // {3}{R} from the hand, {2}{R} from exile.
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    assert!(cast_from(&s, P1, card, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// The exiled card can be a land, played even once Savvy Trader is gone (the
/// ruling), and the reduction takes no colored mana.
#[test]
fn savvy_trader_exiles_a_land_and_reduces_only_generic_mana() {
    let s = Scenario::new()
        .hand(P0, &[SAVVY_TRADER, LIGHTNING_BOLT])
        .graveyard(P0, &[FOREST, ARMY_OF_THE_DAMNED])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &SAVVY_TRADER, vec![]);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(forest)]),
        None => s,
    };
    let s = resolve_top(&s);
    let card = exiled(&s, &FOREST);
    // Flashback {7}{B}{B}{B}: {6}{B}{B}{B} is enough, {7}{B}{B} isn't.
    let army = s.find_in_graveyard(P0, &ARMY_OF_THE_DAMNED).unwrap();
    let flashback = |black: u32, green: u32| {
        let s = Scenario::new()
            .mana(P0, ManaType::Black, black)
            .mana(P0, ManaType::Green, green)
            .add_to(&s);
        let payment = Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        };
        cast_from(&s, P0, army, vec![], payment)
    };
    assert!(flashback(3, 5).is_ok(), "and the {{R}} for the Bolt");
    assert!(flashback(3, 4).is_err());
    assert!(flashback(2, 9).is_err());
    let trader = bf(&s, P0, &SAVVY_TRADER);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(trader)]);
    assert!(s.find_on_battlefield(P0, &SAVVY_TRADER).is_none());
    let s = act(&s, GameAction::play_land(P0, card).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Tower Winder: a Command Tower from the library or the graveyard; only
/// searching the library shuffles.
#[test]
fn tower_winder_finds_command_tower_in_either_zone() {
    let s = Scenario::new()
        .hand(P0, &[TOWER_WINDER])
        .library(P0, &[FOREST, COMMAND_TOWER, SWAMP])
        .graveyard(P0, &[COMMAND_TOWER, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let library = find_in_library(&s, P0, &COMMAND_TOWER).unwrap();
    let graveyard = s.find_in_graveyard(P0, &COMMAND_TOWER).unwrap();
    let s = play(&s, P0, &TOWER_WINDER, vec![]);
    let winder = bf(&s, P0, &TOWER_WINDER);
    assert!(s.has_keyword(winder, Keyword::Reach) && s.has_keyword(winder, Keyword::Deathtouch));
    let s = resolve_top(&s);
    let candidates = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    let both = option(&s, P0, 2);
    let found = candidates(&both);
    assert_eq!(found.len(), 2);
    assert!(found.contains(&library) && found.contains(&graveyard));
    let taken = choose(&both, P0, vec![library]);
    assert!(taken.find_in_hand(P0, &COMMAND_TOWER).is_some());
    assert_eq!(taken.player(P0).library.len(), 2);
    let only = option(&s, P0, 1);
    assert_eq!(candidates(&only), vec![graveyard]);
    let taken = choose(&only, P0, vec![graveyard]);
    assert!(taken.find_in_hand(P0, &COMMAND_TOWER).is_some());
    assert_eq!(taken.player(P0).library, s.player(P0).library);
}

/// Vengeful Regrowth: as many Plant Warriors as lands returned, not as were
/// targeted (the ruling), the lands tapped.
#[test]
fn vengeful_regrowth_makes_a_plant_for_each_land_returned() {
    let warriors = |s: &GameState| s.find_all_on_battlefield(P0, &cards::token_ids::PLANT_WARRIOR);
    let s = Scenario::new()
        .hand(P0, &[VENGEFUL_REGROWTH])
        .graveyard(P0, &[FOREST, SWAMP, ISLAND, PLAINS, SHOCK])
        .battlefield(P1, &[TORMODS_CRYPT])
        .mana(P0, ManaType::Green, 6)
        .build();
    let gy = |card: &OracleId| Target::Object(s.find_in_graveyard(P0, card).unwrap());
    let four = vec![gy(&FOREST), gy(&SWAMP), gy(&ISLAND), gy(&PLAINS)];
    let cast = |targets| try_cast(&s, P0, &VENGEFUL_REGROWTH, targets, Payment::from_pool());
    assert!(cast(four.clone()).is_err());
    assert!(cast(vec![gy(&SHOCK)]).is_err());
    let three = cast(four[..3].to_vec()).unwrap();
    let done = resolve_top(&three);
    assert_eq!(done.find_on_battlefield(P0, &PLAINS), None);
    for land in [FOREST, SWAMP, ISLAND] {
        assert!(done.object(bf(&done, P0, &land)).unwrap().tapped);
    }
    let tokens = warriors(&done);
    assert_eq!(tokens.len(), 3);
    assert_eq!(pt(&done, tokens[0]), (4, 2));
    assert!(done.has_keyword(tokens[0], Keyword::Reach));
    assert!(!done.object(tokens[0]).unwrap().tapped);
    let none = resolve_top(&cast(vec![]).unwrap());
    assert!(warriors(&none).is_empty());
}

/// Two of three targets gone in response: one land, one Plant Warrior.
#[test]
fn vengeful_regrowth_counts_only_the_lands_still_there() {
    let s = Scenario::new()
        .hand(P0, &[VENGEFUL_REGROWTH])
        .graveyard(P0, &[FOREST, SWAMP])
        .hand(P1, &[CLING_TO_DUST])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Green, 6)
        .mana(P1, ManaType::Black, 1)
        .build();
    let forest = Target::Object(s.find_in_graveyard(P0, &FOREST).unwrap());
    let swamp = Target::Object(s.find_in_graveyard(P0, &SWAMP).unwrap());
    let s = cast(
        &s,
        P0,
        &VENGEFUL_REGROWTH,
        vec![forest, swamp],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &CLING_TO_DUST, vec![forest], Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &SWAMP).is_some());
    assert_eq!(
        s.find_all_on_battlefield(P0, &cards::token_ids::PLANT_WARRIOR)
            .len(),
        1
    );
}

/// Flashback {6}{G}{G}, then it's exiled.
#[test]
fn vengeful_regrowth_flashes_back() {
    let s = Scenario::new()
        .graveyard(P0, &[VENGEFUL_REGROWTH, FOREST])
        .mana(P0, ManaType::Green, 8)
        .build();
    let card = s.find_in_graveyard(P0, &VENGEFUL_REGROWTH).unwrap();
    let forest = Target::Object(s.find_in_graveyard(P0, &FOREST).unwrap());
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![forest], payment).unwrap());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    exiled(&s, &VENGEFUL_REGROWTH);
}
