//! Commander 2018 (C18): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// How many cards the pending choice allows at most.
fn at_most(s: &GameState) -> usize {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { max, .. },
            ..
        }) => *max,
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Boreas Charger dies: as many Plains cards (Savannah among them) as the
/// opponent has lands more, one onto the battlefield tapped, the rest to
/// the hand.
#[test]
fn boreas_charger_catches_up_on_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[BOREAS_CHARGER, ISLAND])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[PLAINS, SAVANNAH, FOREST, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let charger = bf(&s, P0, &BOREAS_CHARGER);
    assert!(s.has_keyword(charger, Keyword::Flying));
    let s = resolve_top(&play(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(charger)],
    ));
    assert_eq!(at_most(&s), 2);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let savannah = find_in_library(&s, P0, &SAVANNAH).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![plains, forest],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![plains, savannah]);
    let s = choose(&s, P0, vec![savannah]);
    let land = bf(&s, P0, &SAVANNAH);
    assert!(s.object(land).unwrap().tapped);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Boreas Charger's rulings: fewer may be found (the only one enters); with
/// no opponent ahead nothing is found.
#[test]
fn boreas_charger_with_fewer_or_no_plains_to_find() {
    let with = |theirs: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[BOREAS_CHARGER, ISLAND, ISLAND])
            .battlefield(P1, &vec![FOREST; theirs])
            .hand(P0, &[UNSUMMON])
            .library(P0, &[PLAINS, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let charger = bf(&s, P0, &BOREAS_CHARGER);
        resolve_top(&play(&s, P0, &UNSUMMON, vec![Target::Object(charger)]))
    };
    let s = with(5);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![plains]),
        None => s,
    };
    assert!(s.object(bf(&s, P0, &PLAINS)).unwrap().tapped);
    for theirs in [0, 2] {
        let mut s = with(theirs);
        if s.pending.is_some() {
            assert_eq!(at_most(&s), 0);
            s = choose(&s, P0, vec![]);
        }
        assert!(s.find_on_battlefield(P0, &PLAINS).is_none());
        assert_eq!(s.player(P0).library.len(), 2);
        assert_eq!(s.player(P0).hand.len(), 1, "only the Charger");
    }
}

/// Heavenly Blademaster takes the Auras and Equipment its controller
/// chooses, and the other creatures get +1/+1 for each on it. An Aura that
/// can't enchant it, and an opponent's Equipment, can't be chosen.
#[test]
fn heavenly_blademaster_takes_auras_and_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BAD_MOON, SHORT_SWORD])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P0, &FEEDBACK, P0, &BAD_MOON)
        .battlefield(P1, &[SHORT_SWORD, SERRA_ANGEL])
        .hand(P0, &[HEAVENLY_BLADEMASTER])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (aura, sword) = (bf(&s, P0, &HOLY_STRENGTH), bf(&s, P0, &SHORT_SWORD));
    let s = resolve_top(&play(&s, P0, &HEAVENLY_BLADEMASTER, vec![]));
    let angel = bf(&s, P0, &HEAVENLY_BLADEMASTER);
    for other in [bf(&s, P0, &FEEDBACK), bf(&s, P1, &SHORT_SWORD)] {
        let refused = GameAction::ChooseObjects {
            player: P0,
            objects: vec![aura, other],
        };
        assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    }
    let none = choose(&s, P0, vec![]);
    assert_eq!((pt(&none, angel), pt(&none, bears)), ((3, 6), (3, 4)));
    let one = choose(&s, P0, vec![sword]);
    assert_eq!((pt(&one, angel), pt(&one, bears)), ((4, 7), (4, 5)));
    let both = choose(&s, P0, vec![aura, sword]);
    assert_eq!((pt(&both, angel), pt(&both, bears)), ((5, 9), (4, 4)));
    assert_eq!(pt(&both, bf(&both, P1, &SERRA_ANGEL)), (4, 4));
    assert!(both.has_keyword(angel, Keyword::DoubleStrike));
    assert!(both.has_keyword(angel, Keyword::Flying));
}

/// Heavenly Blademaster's ruling: if it's gone as the ability resolves,
/// what was to be attached stays where it is.
#[test]
fn heavenly_blademaster_gone_takes_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHORT_SWORD, P0, &GRIZZLY_BEARS)
        .hand(P0, &[HEAVENLY_BLADEMASTER, UNSUMMON])
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sword = bf(&s, P0, &SHORT_SWORD);
    let s = play(&s, P0, &HEAVENLY_BLADEMASTER, vec![]);
    let angel = bf(&s, P0, &HEAVENLY_BLADEMASTER);
    let s = resolve_top(&play(&s, P0, &UNSUMMON, vec![Target::Object(angel)]));
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![sword]),
        None => s,
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3), "still equipped");
}

/// Loyal Unicorn: with your commander, combat damage to creatures you
/// control is prevented this turn (even once the Unicorn is gone), and the
/// others gain vigilance. The opponent's creatures aren't protected, and
/// noncombat damage isn't prevented.
#[test]
fn loyal_unicorn_protects_your_creatures_in_combat() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&LOYAL_UNICORN))
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, GRAY_OGRE])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(!s.has_keyword(bf(&s, P1, &BEAR_CUB), Keyword::Vigilance));
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    assert!(!s.object(bears).unwrap().tapped);
    let s = to_declare_blockers(&s);
    let (cub, ogre) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &GRAY_OGRE));
    let s = try_declare_blocks(&s, P1, &[(cub, bears), (ogre, giant)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRAY_OGRE).is_none());
}

/// Loyal Unicorn without a commander: its ability doesn't trigger, and it
/// has vigilance itself.
#[test]
fn loyal_unicorn_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[LOYAL_UNICORN, GRIZZLY_BEARS])
        .build();
    let s = to_declare_attackers(&s);
    assert!(s.stack.is_empty());
    assert!(s.has_keyword(bf(&s, P0, &LOYAL_UNICORN), Keyword::Vigilance));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Vigilance));
}

/// Magus of the Balance, activated on the opponent's turn: lands, then cards
/// in hand, then creatures go down to the fewest, the sacrificed Magus not
/// counting.
#[test]
fn magus_of_the_balance_evens_everything_out() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MAGUS_OF_THE_BALANCE, PLAINS])
        .battlefield(
            P1,
            &[FOREST, ISLAND, SWAMP, GRIZZLY_BEARS, HILL_GIANT, SOL_RING],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[UNSUMMON, TERROR])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = use_ability(&s, P0, &MAGUS_OF_THE_BALANCE, "Each player", vec![]).unwrap();
    assert!(s.find_on_battlefield(P0, &MAGUS_OF_THE_BALANCE).is_none());
    let s = resolve_top(&s);
    let island = bf(&s, P1, &ISLAND);
    let s = choose(&s, P1, vec![island]);
    assert_eq!(s.find_all_on_battlefield(P1, &FOREST).len(), 0);
    let terror = s.find_in_hand(P1, &TERROR).unwrap();
    let s = choose(&s, P1, vec![terror]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.pending.is_none(), "no creatures are kept");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Empyrial Storm: a copy for each time you've cast your commander from the
/// command zone this game, none without a commander.
#[test]
fn empyrial_storm_copies_itself_for_each_commander_cast() {
    let s = Scenario::new()
        .card_in_command_zone(P0, test_commander())
        .card_in_command_zone(P0, test_commander())
        .card_in_hand(P0, with_commanders(&EMPYRIAL_STORM))
        .hand(P0, &[EMPYRIAL_STORM])
        .mana(P0, ManaType::White, 12)
        .build();
    let angels = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Angel Token")
            .count()
    };
    let mut s = s;
    for card in s.command.clone() {
        s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    }
    let hand = s.player(P0).hand.clone();
    let real = cast_from(&s, P0, hand[0], vec![], Payment::from_pool()).unwrap();
    let real_angels = angels(&resolve_stack(&real));
    let other = cast_from(&s, P0, hand[1], vec![], Payment::from_pool()).unwrap();
    let other_angels = angels(&resolve_stack(&other));
    assert_eq!(
        (real_angels.min(other_angels), real_angels.max(other_angels)),
        (1, 3)
    );
    let angel = resolve_stack(&other);
    let angel = angel
        .permanents()
        .find(|o| o.card.name == "Angel Token")
        .unwrap()
        .id;
    assert_eq!(pt(&resolve_stack(&other), angel), (4, 4));
}
