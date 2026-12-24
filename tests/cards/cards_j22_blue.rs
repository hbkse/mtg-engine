//! Jumpstart 2022 (J22) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// +1/+1 counters on a permanent.
fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's tokens with this name ("Drake" for a "Drake Token", 111.4).
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.card.name == format!("{name} Token")
        })
        .collect()
}

/// Alandra, Sky Dreamer: the second card drawn makes a Drake; the fifth
/// gives Alandra and your Drakes, not your other creatures, +X/+X for the
/// cards in your hand then, a bonus that doesn't change later.
#[test]
fn alandra_makes_a_drake_then_pumps_them() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ALANDRA_SKY_DREAMER, WIND_DRAKE, BEAR_CUB])
        .battlefield(P1, &[WIND_DRAKE])
        .hand(P0, &[DIVINATION, CONCENTRATE, LIGHTNING_BOLT])
        .unknown_library(P0, 10)
        .build();
    let alandra = bf(&s, P0, &ALANDRA_SKY_DREAMER);
    let s = play(&s, P0, &DIVINATION, vec![]);
    let s = resolve_stack(&s);
    let drake = tokens(&s, P0, "Drake")[0];
    assert_eq!(pt(&s, drake), (2, 2));
    assert!(s.has_keyword(drake, Keyword::Flying));

    let s = play(&s, P0, &CONCENTRATE, vec![]);
    assert_eq!(s.stack.len(), 1, "the third and fourth cards do nothing");
    // Five drawn, plus the Bolt.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 6);
    assert_eq!(tokens(&s, P0, "Drake").len(), 1);
    assert_eq!(pt(&s, alandra), (8, 10));
    assert_eq!(pt(&s, drake), (8, 8));
    assert_eq!(pt(&s, bf(&s, P0, &WIND_DRAKE)), (8, 8));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &WIND_DRAKE)), (2, 2));
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, alandra), (8, 10), "X is locked in");
}

/// Biblioplex Kraken: scry 3 as it enters; returning another creature you
/// control as it attacks makes it unblockable, declining doesn't.
#[test]
fn biblioplex_kraken_returns_a_creature_to_slip_past() {
    let s = pool_for(Scenario::new(), P0, "{4}{U}")
        .hand(P0, &[BIBLIOPLEX_KRAKEN])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &BIBLIOPLEX_KRAKEN, vec![]));
    assert!(
        matches!(&s.pending, Some(Decision::EffectChoice { choice: EffectChoice::Scry { looked }, .. }) if looked.len() == 3)
    );

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BIBLIOPLEX_KRAKEN, BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let kraken = bf(&s, P0, &BIBLIOPLEX_KRAKEN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let asked = resolve_top(&attack(&s, P0, &[kraken], P1));
    assert!(asked.pending.is_some());
    let returned = returning(&asked, Some(bear));
    assert!(returned.find_in_hand(P0, &BEAR_CUB).is_some());
    let s = to_declare_blockers(&returned);
    assert!(try_declare_blocks(&s, P1, &[(angel, kraken)]).is_err());

    let s = to_declare_blockers(&returning(&asked, None));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(try_declare_blocks(&s, P1, &[(angel, kraken)]).is_ok());
}

/// Answers "you may return another creature you control": this one, or none.
fn returning(s: &GameState, creature: Option<ObjectId>) -> GameState {
    let choosing = |s: &GameState| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            })
        )
    };
    if choosing(s) {
        return choose(s, P0, creature.into_iter().collect());
    }
    let s = option(s, P0, usize::from(creature.is_none()));
    match creature {
        Some(c) if choosing(&s) => choose(&s, P0, vec![c]),
        _ => s,
    }
}

/// Hold for Questioning on a planeswalker: a Clue, and no loyalty
/// abilities.
#[test]
fn hold_for_questioning_silences_a_planeswalker() {
    let s = pool_for(Scenario::new(), P0, "{3}{U}")
        .hand(P0, &[HOLD_FOR_QUESTIONING])
        .battlefield(P1, &[JACE_BELEREN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let jace = bf(&s, P1, &JACE_BELEREN);
    let s = play(&s, P0, &HOLD_FOR_QUESTIONING, vec![Target::Object(jace)]);
    let s = resolve_top(&s);
    assert!(s.object(jace).unwrap().tapped);
    assert_eq!(tokens(&s, P0, "Clue").len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(jace).unwrap().tapped);
    assert!(activate(&s, P1, jace, 0, vec![], Payment::from_pool()).is_err());
}

/// Hold for Questioning: a mana creature stays tapped and gives no mana,
/// though another effect could untap it; without the Aura it untaps.
#[test]
fn hold_for_questioning_stops_mana_abilities() {
    let at_main = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
        })
    };
    let base = || {
        Scenario::new()
            .battlefield_tapped(P1, &[LLANOWAR_ELVES])
            .unknown_library(P1, 5)
    };
    let free = at_main(&base().build());
    assert!(!free.object(bf(&free, P1, &LLANOWAR_ELVES)).unwrap().tapped);
    let held = base()
        .attached(P0, &HOLD_FOR_QUESTIONING, P1, &LLANOWAR_ELVES)
        .build();
    let held = at_main(&held);
    let elves = bf(&held, P1, &LLANOWAR_ELVES);
    assert!(held.object(elves).unwrap().tapped);
    let untapped = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .attached(P1, &HOLD_FOR_QUESTIONING, P0, &LLANOWAR_ELVES)
        .build();
    let elves = bf(&untapped, P0, &LLANOWAR_ELVES);
    assert!(activate(&untapped, P0, elves, 0, vec![], Payment::from_pool()).is_err());
}

/// Isu the Abominable: a snow land and a snow spell can be played from the
/// top of the library, a nonsnow card can't.
#[test]
fn isu_plays_snow_cards_from_the_top() {
    let with_top = |card: OracleId| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[ISU_THE_ABOMINABLE])
            .library(P0, &[card, FOREST])
            .build()
    };
    let s = with_top(SNOW_COVERED_ISLAND);
    let land = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, land).build());
    assert!(s.find_on_battlefield(P0, &SNOW_COVERED_ISLAND).is_some());
    assert_eq!(s.stack.len(), 1, "another snow permanent entered");

    let s = with_top(BOREAL_DRUID);
    let druid = s.player(P0).library[0];
    assert!(cast_from(&s, P0, druid, vec![], Payment::from_pool()).is_ok());

    let s = with_top(LLANOWAR_ELVES);
    let elves = s.player(P0).library[0];
    assert!(cast_from(&s, P0, elves, vec![], Payment::from_pool()).is_err());
    let s = with_top(FOREST);
    let forest = s.player(P0).library[0];
    let play = GameAction::play_land(P0, forest).build();
    assert!(apply(&s, play, &ApplyFlags::NONE).is_err());
}

/// Isu the Abominable: {G}, {W} or {U} buys one counter as a snow permanent
/// enters under your control; {R} doesn't, and a nonsnow land asks nothing.
#[test]
fn isu_grows_for_green_white_or_blue() {
    let with_mana = |mana: ManaType, land: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[ISU_THE_ABOMINABLE])
            .hand(P0, std::slice::from_ref(&land))
            .mana(P0, mana, 2)
            .build();
        play_land(&s, P0, &land)
    };
    let nonsnow = with_mana(ManaType::Green, FOREST);
    assert!(nonsnow.stack.is_empty());
    for (i, mana) in [ManaType::Green, ManaType::White, ManaType::Blue]
        .into_iter()
        .enumerate()
    {
        let s = resolve_top(&with_mana(mana, SNOW_COVERED_FOREST));
        assert!(s.pending.is_some(), "{mana:?}");
        let _ = i;
        let paid = paying_one_mana(&s);
        assert_eq!(
            plus(&paid, bf(&paid, P0, &ISU_THE_ABOMINABLE)),
            1,
            "{mana:?}"
        );
        assert_eq!(paid.player(P0).mana_pool.total(), 1);
    }
    let red = resolve_top(&with_mana(ManaType::Red, SNOW_COVERED_FOREST));
    assert_eq!(plus(&red, bf(&red, P0, &ISU_THE_ABOMINABLE)), 0);
}

/// Pays "{G}, {W}, or {U}" with whatever is in the pool, taking the first
/// way offered that the pool can pay.
fn paying_one_mana(s: &GameState) -> GameState {
    let answers = |s: &GameState| {
        let mut next: Vec<GameState> = (0..4)
            .filter_map(|option| {
                let a = GameAction::ChooseOption { player: P0, option };
                apply(s, a, &ApplyFlags::NONE).ok()
            })
            .collect();
        let pay = GameAction::PayCost {
            player: P0,
            payment: Some(Payment::from_pool()),
        };
        next.extend(apply(s, pay, &ApplyFlags::NONE).ok());
        next
    };
    let mut positions = vec![s.clone()];
    for _ in 0..3 {
        for p in &positions {
            if p.pending.is_none() && plus(p, bf(p, P0, &ISU_THE_ABOMINABLE)) == 1 {
                return p.clone();
            }
        }
        positions = positions.iter().flat_map(answers).collect();
    }
    panic!("no way to pay");
}

/// Launch Mishap counters a creature or planeswalker spell and makes a
/// Thopter; a noncreature spell isn't a target.
#[test]
fn launch_mishap_counters_and_makes_a_thopter() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[BEAR_CUB, JACE_BELEREN, DIVINATION])
        .hand(P1, &[LAUNCH_MISHAP])
        .unknown_library(P0, 5)
        .build();
    let respond = |card: &OracleId| {
        let s = cast(&s, P0, card, vec![], Payment::from_pool());
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        try_cast(
            &s,
            P1,
            &LAUNCH_MISHAP,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
    };
    for card in [&BEAR_CUB, &JACE_BELEREN] {
        let s = resolve_top(&respond(card).unwrap());
        assert!(s.stack.is_empty());
        assert!(s.find_in_graveyard(P0, card).is_some());
        let thopter = tokens(&s, P1, "Thopter")[0];
        assert_eq!(pt(&s, thopter), (1, 1));
        assert!(s.has_keyword(thopter, Keyword::Flying));
    }
    assert!(respond(&DIVINATION).is_err());
}

/// Merfolk Pupil loots as it enters, and again from the graveyard, exiled.
#[test]
fn merfolk_pupil_loots_twice() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MERFOLK_PUPIL, FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &MERFOLK_PUPIL, vec![]));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    let s = pool_for(Scenario::new(), P0, "{1}{U}")
        .graveyard(P0, &[MERFOLK_PUPIL])
        .unknown_library(P0, 5)
        .build();
    let s = activate_from_graveyard(&s, P0, &MERFOLK_PUPIL, "Exile this", Payment::from_pool());
    exiled(&s, &MERFOLK_PUPIL);
    // The only card in hand is discarded without asking.
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Casts Pirated Copy copying `of`, from a position where P0 can pay.
fn pirated(s: &GameState, of: ObjectId) -> (GameState, ObjectId) {
    let before = s.permanents_controlled_by(P0);
    let s = play(s, P0, &PIRATED_COPY, vec![]);
    let s = choose(&s, P0, vec![of]);
    let new = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| !before.contains(id))
        .unwrap();
    (s, new)
}

/// Pirated Copy: a Pirate too, and any creature with its name (the
/// original, whoever controls it) dealing combat damage to a player draws
/// its controller a card.
#[test]
fn pirated_copy_draws_for_its_namesakes() {
    let s = pool_for(Scenario::new(), P0, "{4}{U}")
        .hand(P0, &[PIRATED_COPY])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let (s, copy) = pirated(&s, bear);
    let c = s.characteristics(copy).unwrap();
    assert_eq!(c.name, "Bear Cub");
    assert!(c.has_subtype("Pirate") && c.has_subtype("Bear"));
    assert_eq!(pt(&s, copy), (2, 2));
    // The original and a creature with another name: one card.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear, giant], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    // The opponent's Bear Cub hits P0: P0 draws.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[theirs], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).hand.len(), 2);
    // Itself.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let before = s.player(P0).hand.len();
    let s = attack(&s, P0, &[copy], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), before + 1);
}

/// Pirated Copy's rulings: copying a land that's only a creature for now
/// doesn't make it a Pirate, though it has the ability; copying nothing it's
/// a 0/0 that dies.
#[test]
fn pirated_copy_of_a_land_is_no_pirate() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PIRATED_COPY])
        .battlefield(P0, &[TREETOP_VILLAGE, BEAR_CUB])
        .build();
    let village = bf(&s, P0, &TREETOP_VILLAGE);
    let i = ability_index(&s, village, "becomes a 3/3");
    let s = resolve_top(&activate(&s, P0, village, i, vec![], Payment::from_pool()).unwrap());
    let (animated, copy) = pirated(&s, village);
    let c = animated.characteristics(copy).unwrap();
    assert_eq!(c.name, "Treetop Village");
    assert!(!c.has_subtype("Pirate"));
    ability_index(&animated, copy, "another creature with the same name");

    let s = play(&s, P0, &PIRATED_COPY, vec![]);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_graveyard(P0, &PIRATED_COPY).is_some());
}

/// Soul Read: counters a spell unless {4} is paid, or draws two.
#[test]
fn soul_read_counters_or_draws() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[BEAR_CUB])
        .hand(P1, &[SOUL_READ])
        .unknown_library(P1, 5)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let tax = resolve_top(&cast_mode(
        &s,
        P1,
        &SOUL_READ,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    let before = tax.player(P0).mana_pool.total();
    let paid = pay(&tax, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).mana_pool.total(), before - 4);
    assert_eq!(paid.stack.len(), 1);
    let countered = pay(&tax, P0, None);
    assert!(countered.stack.is_empty());
    let drew = resolve_top(&cast_mode(
        &s,
        P1,
        &SOUL_READ,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(drew.player(P1).hand.len(), 2);
    assert_eq!(drew.stack.len(), 1);
}

/// Synchronized Eviction: {2} less with two creatures of a shared type; the
/// permanent goes second from the top; a land isn't a target.
#[test]
fn synchronized_eviction_tucks_second() {
    let with = |mine: &[OracleId]| {
        pool_for(Scenario::new(), P0, "{2}{U}")
            .hand(P0, &[SYNCHRONIZED_EVICTION])
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT, FOREST, BEAR_CUB])
            .library(P1, &[ISLAND, SWAMP])
            .build()
    };
    let aim = |s: &GameState, at: &OracleId| {
        let at = bf(s, P1, at);
        try_cast(
            s,
            P0,
            &SYNCHRONIZED_EVICTION,
            vec![Target::Object(at)],
            Payment::from_pool(),
        )
    };
    // A Bear and a Giant share no type (nor does the opponent's Giant help).
    assert!(aim(&with(&[BEAR_CUB, HILL_GIANT]), &HILL_GIANT).is_err());
    let s = with(&[BEAR_CUB, BEAR_CUB]);
    assert!(aim(&s, &FOREST).is_err());
    let s = resolve_top(&aim(&s, &HILL_GIANT).unwrap());
    let giant = find_in_library(&s, P1, &HILL_GIANT).unwrap();
    assert_eq!(
        s.player(P1).library.iter().position(|c| *c == giant),
        Some(1)
    );
}

/// Kenessos: "if you would scry a number of cards, scry that many cards plus
/// one instead"; its ability puts a sea monster from the top onto the
/// battlefield, or leaves the card there, or puts it on the bottom.
#[test]
fn kenessos_sees_further_and_calls_sea_monsters() {
    let on_top = |top: OracleId| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[KENESSOS_PRIEST_OF_THASSA])
            .library(P0, &[top, FOREST, ISLAND])
            .build();
        resolve_top(
            &use_ability(
                &s,
                P0,
                &KENESSOS_PRIEST_OF_THASSA,
                "Look at the top",
                vec![],
            )
            .unwrap(),
        )
    };
    let asked = on_top(SHORECRASHER_ELEMENTAL);
    let kept = option(&asked, P0, 0);
    assert!(find_in_library(&kept, P0, &SHORECRASHER_ELEMENTAL).is_some());
    let kraken = CardDefinition::creature(
        OracleId::new("test-kraken"),
        "Test Kraken",
        "{9}",
        &["Kraken"],
        8,
        8,
    );
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KENESSOS_PRIEST_OF_THASSA])
        .card_in_library(P0, kraken)
        .build();
    let use_it = |s: &GameState| {
        let ability = "Look at the top";
        resolve_top(&use_ability(s, P0, &KENESSOS_PRIEST_OF_THASSA, ability, vec![]).unwrap())
    };
    let s = use_it(&s);
    let card = s.player(P0).library[0];
    let put = choose(&s, P0, vec![card]);
    assert!(put.find_on_battlefield_named(P0, "Test Kraken").is_some());
    assert!(put.pending.is_none());
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_some(), "it may still go to the bottom");
    // The bottom: a card that isn't one of them.
    let s = option(&asked, P0, 1);
    let bottom = s.player(P0).library.last().copied().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.name,
        "Shorecrasher Elemental"
    );
}

/// Kenessos and a card that says "scry 1".
#[test]
fn kenessos_scries_one_more() {
    let peek = CardDefinition::sorcery(OracleId::new("test-peek"), "Peek", "{0}")
        .spell(vec![], Effect::Scry(Amount::Fixed(1)));
    let s = Scenario::new()
        .battlefield(P0, &[KENESSOS_PRIEST_OF_THASSA])
        .card_in_hand(P0, peek)
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let peek = s.find_in_hand_named(P0, "Peek").unwrap();
    let s = resolve_top(&cast_from(&s, P0, peek, vec![], Payment::default()).unwrap());
    let two = s.player(P0).library.iter().take(2).copied().collect();
    let s = choose(&s, P0, two);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Swamp");
}
