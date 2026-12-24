//! Throne of Eldraine (ELD) multicolored cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::turn::Step;

use mtg_engine::*;

/// Outlaws' Merriment: at the beginning of your upkeep one of the three
/// tokens, chosen at random with no decision, is created.
#[test]
fn outlaws_merriment_creates_a_random_one_of_three_tokens() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..24 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::Untap)
            .battlefield(P0, &[OUTLAWS_MERRIMENT])
            .library(P0, &[FOREST; 3])
            .build();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        assert!(s.pending.is_none(), "nobody chooses");
        let s = resolve_top(&s);
        let tokens: Vec<_> = s
            .permanents()
            .filter(|o| o.card.is_token)
            .map(|o| (o.card.name.clone(), s.power(o.id), s.toughness(o.id)))
            .collect();
        assert_eq!(tokens.len(), 1);
        let (name, p, t) = tokens[0].clone();
        let expected = match name.as_str() {
            "Human Warrior Token" => (Some(3), Some(1)),
            "Human Cleric Token" => (Some(2), Some(1)),
            "Human Rogue Token" => (Some(1), Some(2)),
            other => panic!("unexpected token {other}"),
        };
        assert_eq!((p, t), expected);
        seen.insert(name);
    }
    assert_eq!(seen.len(), 3, "each may come up: {seen:?}");
}

/// Drown in the Loch: counters a spell or destroys a creature whose mana
/// value is at most the number of cards in its controller's graveyard.
#[test]
fn drown_in_the_loch_counts_its_targets_controllers_graveyard() {
    // Destroy mode: the opponent's two-card graveyard allows their Bears,
    // not the caster's own (empty graveyard).
    let s = Scenario::new()
        .hand(P0, &[DROWN_IN_THE_LOCH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &DROWN_IN_THE_LOCH).unwrap();
    let try_mode = |target: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_mode(mine).is_err());
    let s = resolve_top(&try_mode(theirs).unwrap());
    assert!(s.object(theirs).is_none());

    // Counter mode: the opponent's two-mana spell, with two cards in their
    // graveyard.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .graveyard(P1, &[FOREST, FOREST])
        .hand(P0, &[DROWN_IN_THE_LOCH])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_mode(
        &s,
        P0,
        &DROWN_IN_THE_LOCH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn settle_targets(mut s: GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn ability_where(s: &GameState, id: ObjectId, f: impl Fn(&Ability) -> bool) -> usize {
    s.abilities_of(id).iter().position(f).unwrap()
}

/// Dance of the Manse: "Return up to X target artifact and/or non-Aura
/// enchantment cards each with mana value X or less from your graveyard to
/// the battlefield. If X is 6 or more, those permanents are 4/4 creatures."
#[test]
fn dance_of_the_manse_returns_cheap_artifacts_and_non_aura_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[DANCE_OF_THE_MANSE])
        .graveyard(
            P0,
            &[
                SOL_RING,
                DEAFENING_SILENCE,
                ARMOR_OF_FAITH,
                RULE_OF_LAW,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let gy = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    // An Aura, a card of mana value 3, and a creature are all illegal at X=2.
    for bad in [ARMOR_OF_FAITH, RULE_OF_LAW, GRIZZLY_BEARS] {
        let card = s.find_in_hand(P0, &DANCE_OF_THE_MANSE).unwrap();
        let r = apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(gy(&bad))])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        );
        assert!(r.is_err(), "{bad} is not a legal target");
    }
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DANCE_OF_THE_MANSE,
        vec![
            Target::Object(gy(&SOL_RING)),
            Target::Object(gy(&DEAFENING_SILENCE)),
        ],
        2,
        Payment::from_pool(),
    ));
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(s.find_on_battlefield(P0, &DEAFENING_SILENCE).is_some());
    assert_eq!(s.power(ring), None, "X < 6: still not a creature");
}

/// Ruling: they enter as 4/4 creatures (rule 611.2e), so "whenever another
/// creature enters" (Soul Warden) sees both.
#[test]
fn dance_of_the_manse_with_six_makes_four_four_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_WARDEN])
        .hand(P0, &[DANCE_OF_THE_MANSE])
        .graveyard(P0, &[SOL_RING, DEAFENING_SILENCE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let silence = s.find_in_graveyard(P0, &DEAFENING_SILENCE).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DANCE_OF_THE_MANSE,
        vec![Target::Object(ring), Target::Object(silence)],
        6,
        Payment::from_pool(),
    ));
    for card in [SOL_RING, DEAFENING_SILENCE] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(pt(&s, id), (Some(4), Some(4)), "{card}");
    }
    assert_eq!(s.stack.len(), 2, "Soul Warden saw two creatures enter");
}

/// Doom Foretold.
fn doom_upkeep(p1_field: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::End)
        .battlefield(P0, &[DOOM_FORETOLD])
        .battlefield(P1, p1_field)
        .hand(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some())
}

#[test]
fn doom_foretold_makes_a_player_sacrifice_a_permanent() {
    let s = doom_upkeep(&[SOL_RING, FOREST]);
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    // The only nonland, nontoken permanent goes.
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &DOOM_FORETOLD).is_some());
}

#[test]
fn doom_foretold_pays_off_when_the_player_can_t_sacrifice() {
    // Only a land: they can't.
    let s = doom_upkeep(&[FOREST]);
    let hand0 = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.player(P1).hand.is_empty(), "discarded their card");
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), hand0 + 1);
    assert_eq!(count_named(&s, P0, "Knight Token"), 1);
    assert!(s.find_on_battlefield(P0, &DOOM_FORETOLD).is_none());
}

#[test]
fn doom_foretold_ignores_tokens_when_checking() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::End)
        .battlefield(P0, &[DOOM_FORETOLD])
        .permanent(P1, food())
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    // A Food token isn't a legal sacrifice, so the second half happens.
    assert!(s.find_on_battlefield(P0, &DOOM_FORETOLD).is_none());
}

/// Escape to the Wilds.
#[test]
fn escape_to_the_wilds_exiles_five_and_allows_an_additional_land() {
    let s = Scenario::new()
        .hand(P0, &[ESCAPE_TO_THE_WILDS, PLAINS])
        .library(
            P0,
            &[FOREST, ISLAND, SWAMP, GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN],
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ESCAPE_TO_THE_WILDS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
    // Two lands this turn: one from hand, one from exile.
    let s = play_land(&s, P0, &PLAINS);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // But not a third.
    let island = exiled(&s, &ISLAND);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, island).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Faeburrow Elder.
#[test]
fn faeburrow_elder_counts_colors_among_your_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[FAEBURROW_ELDER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let elder = s.find_on_battlefield(P0, &FAEBURROW_ELDER).unwrap();
    assert!(s.has_keyword(elder, Keyword::Vigilance));
    // Green and white.
    assert_eq!(pt(&s, elder), (Some(2), Some(2)));
    let s2 = Scenario::new()
        .battlefield(P0, &[FAEBURROW_ELDER, HILL_GIANT])
        .build();
    let elder = s2.find_on_battlefield(P0, &FAEBURROW_ELDER).unwrap();
    assert_eq!(pt(&s2, elder), (Some(3), Some(3)));
}

#[test]
fn faeburrow_elder_taps_for_one_mana_per_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FAEBURROW_ELDER, HILL_GIANT])
        .build();
    let elder = s.find_on_battlefield(P0, &FAEBURROW_ELDER).unwrap();
    let i = ability_where(
        &s,
        elder,
        |a| matches!(a, Ability::Activated(a) if a.mana_ability),
    );
    let s = act(&s, GameAction::activate(P0, elder, i).build());
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

/// Garruk, Cursed Huntsman.
fn garruk_board() -> GameState {
    Scenario::new()
        .battlefield(P0, &[GARRUK_CURSED_HUNTSMAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build()
}

#[test]
fn garruk_makes_two_wolves_that_feed_him() {
    let s = garruk_board();
    let garruk = s.find_on_battlefield(P0, &GARRUK_CURSED_HUNTSMAN).unwrap();
    let i = ability_index(&s, garruk, "Create two 2/2");
    let s = resolve_top(&activate(&s, P0, garruk, i, vec![], Payment::default()).unwrap());
    assert_eq!(count_named(&s, P0, "Wolf Token"), 2);
    let loyalty = s.object(garruk).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty, 5);
    // A Wolf dying puts a loyalty counter on each Garruk you control.
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GARRUK_CURSED_HUNTSMAN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let garruk = s.find_on_battlefield(P0, &GARRUK_CURSED_HUNTSMAN).unwrap();
    let i = ability_index(&s, garruk, "Create two 2/2");
    let s = resolve_top(&activate(&s, P0, garruk, i, vec![], Payment::default()).unwrap());
    let wolf = s.find_on_battlefield_named(P0, "Wolf Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wolf)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.object(garruk).unwrap().counter(&CounterKind::Loyalty), 6);
}

#[test]
fn garruk_destroys_a_creature_and_draws() {
    let s = garruk_board();
    let garruk = s.find_on_battlefield(P0, &GARRUK_CURSED_HUNTSMAN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, garruk, "Destroy target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            garruk,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.object(garruk).unwrap().counter(&CounterKind::Loyalty), 2);
}

#[test]
fn garruk_emblem_pumps_your_creatures_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_CURSED_HUNTSMAN, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &GARRUK_CURSED_HUNTSMAN, CounterKind::Loyalty, 1)
        .build();
    let garruk = s.find_on_battlefield(P0, &GARRUK_CURSED_HUNTSMAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, garruk, "emblem");
    let s = resolve_top(&activate(&s, P0, garruk, i, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(pt(&s, cub), (Some(2), Some(2)));
    assert!(s.find_on_battlefield(P0, &GARRUK_CURSED_HUNTSMAN).is_none());
}

/// Grumgully, the Generous.
#[test]
fn grumgully_adds_a_counter_to_other_non_humans() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, YOUTHFUL_KNIGHT])
        .battlefield(P0, &[GRUMGULLY_THE_GENEROUS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let grum = s.find_on_battlefield(P0, &GRUMGULLY_THE_GENEROUS).unwrap();
    let plus = CounterKind::PlusOnePlusOne;
    assert_eq!(s.object(grum).unwrap().counter(&plus), 0);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().counter(&plus), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &YOUTHFUL_KNIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    assert_eq!(s.object(knight).unwrap().counter(&plus), 0, "a Human");
}

#[test]
fn grumgully_ignores_the_opponent_s_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[GRUMGULLY_THE_GENEROUS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Improbable Alliance.
#[test]
fn improbable_alliance_makes_a_faerie_on_the_second_draw() {
    let s = Scenario::new()
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[IMPROBABLE_ALLIANCE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // Two cards drawn: the second triggers.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let faerie = s
        .find_on_battlefield_named(P0, "Faerie Token")
        .expect("a Faerie");
    assert!(s.has_keyword(faerie, Keyword::Flying));
}

#[test]
fn improbable_alliance_loots_for_six() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPROBABLE_ALLIANCE])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let alliance = s.find_on_battlefield(P0, &IMPROBABLE_ALLIANCE).unwrap();
    let i = ability_index(&s, alliance, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, alliance, i, vec![], Payment::from_pool()).unwrap());
    // Discard a card: two in hand, one to choose.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Inspiring Veteran.
#[test]
fn inspiring_veteran_pumps_other_knights_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[INSPIRING_VETERAN, YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[KNIGHT_OF_THE_KEEP])
        .build();
    let vet = s.find_on_battlefield(P0, &INSPIRING_VETERAN).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &KNIGHT_OF_THE_KEEP).unwrap();
    assert_eq!(pt(&s, vet), (Some(2), Some(2)));
    assert_eq!(pt(&s, knight), (Some(3), Some(2)));
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
    assert_eq!(pt(&s, theirs), (Some(3), Some(2)));
}

/// Lochmere Serpent.
#[test]
fn lochmere_serpent_is_unblockable_for_an_island() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCHMERE_SERPENT, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let serpent = s.find_on_battlefield(P0, &LOCHMERE_SERPENT).unwrap();
    assert!(s.has_keyword(serpent, Keyword::Flash));
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let i = ability_index(&s, serpent, "can't be blocked");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            serpent,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(island)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    // A Swamp can't pay for it.
    let s2 = Scenario::new()
        .battlefield(P0, &[LOCHMERE_SERPENT, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let serpent = s2.find_on_battlefield(P0, &LOCHMERE_SERPENT).unwrap();
    let swamp = s2.find_on_battlefield(P0, &SWAMP).unwrap();
    let i = ability_index(&s2, serpent, "can't be blocked");
    assert!(
        activate(
            &s2,
            P0,
            serpent,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(swamp)],
                ..Payment::from_pool()
            },
        )
        .is_err()
    );
}

#[test]
fn lochmere_serpent_trades_a_swamp_for_life_and_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCHMERE_SERPENT, SWAMP])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let serpent = s.find_on_battlefield(P0, &LOCHMERE_SERPENT).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let i = ability_index(&s, serpent, "gain 1 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            serpent,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(swamp)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn lochmere_serpent_returns_from_the_graveyard_exiling_five_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[LOCHMERE_SERPENT])
        .graveyard(
            P1,
            &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let serpent = s.find_in_graveyard(P0, &LOCHMERE_SERPENT).unwrap();
    let i = ability_index(&s, serpent, "Exile five target");
    let theirs: Vec<ObjectId> = s.player(P1).graveyard.iter().copied().take(5).collect();
    // Exactly five targets.
    assert!(
        activate(
            &s,
            P0,
            serpent,
            i,
            theirs[..4].iter().map(|t| Target::Object(*t)).collect(),
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            serpent,
            i,
            theirs.iter().map(|t| Target::Object(*t)).collect(),
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &LOCHMERE_SERPENT).is_some());
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.exile.len(), 5);
}

/// Maraleaf Pixie.
#[test]
fn maraleaf_pixie_taps_for_green_or_blue() {
    for mana in [ManaType::Green, ManaType::Blue] {
        let s = Scenario::new().battlefield(P0, &[MARALEAF_PIXIE]).build();
        let pixie = s.find_on_battlefield(P0, &MARALEAF_PIXIE).unwrap();
        assert!(s.has_keyword(pixie, Keyword::Flying));
        let i = ability_where(
            &s,
            pixie,
            |a| matches!(a, Ability::Activated(a) if a.mana_ability),
        );
        let s = activate_for_mana(&s, P0, pixie, i, Payment::default(), mana).unwrap();
        assert_eq!(s.player(P0).mana_pool.total(), 1);
        assert!(s.object(pixie).unwrap().tapped);
    }
}

/// Oko, Thief of Crowns.
fn oko_board(extra: u32) -> GameState {
    Scenario::new()
        .battlefield(P0, &[OKO_THIEF_OF_CROWNS, SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .counters(P0, &OKO_THIEF_OF_CROWNS, CounterKind::Loyalty, extra)
        .build()
}

#[test]
fn oko_makes_food() {
    let s = oko_board(0);
    let oko = s.find_on_battlefield(P0, &OKO_THIEF_OF_CROWNS).unwrap();
    let i = ability_index(&s, oko, "Create a Food");
    let s = resolve_top(&activate(&s, P0, oko, i, vec![], Payment::default()).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    assert_eq!(s.object(oko).unwrap().counter(&CounterKind::Loyalty), 6);
}

#[test]
fn oko_turns_a_creature_or_artifact_into_an_elk() {
    for (owner, card) in [(P1, SERRA_ANGEL), (P0, SOL_RING)] {
        let s = oko_board(0);
        let oko = s.find_on_battlefield(P0, &OKO_THIEF_OF_CROWNS).unwrap();
        let t = s.find_on_battlefield(owner, &card).unwrap();
        let i = ability_index(&s, oko, "Elk");
        let s = resolve_top(
            &activate(&s, P0, oko, i, vec![Target::Object(t)], Payment::default()).unwrap(),
        );
        assert_eq!(pt(&s, t), (Some(3), Some(3)), "{card}");
        assert!(!s.has_keyword(t, Keyword::Flying));
        let c = s.characteristics(t).unwrap();
        assert!(c.has_subtype("Elk"));
        assert_eq!(c.types, vec![CardType::Creature]);
    }
}

#[test]
fn oko_exchanges_control_with_a_small_creature() {
    let s = oko_board(1);
    let oko = s.find_on_battlefield(P0, &OKO_THIEF_OF_CROWNS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, oko, "Exchange control");
    // Power 4 is too much (Serra Angel); the Giant is 3.
    assert!(
        activate(
            &s,
            P0,
            oko,
            i,
            vec![Target::Object(bears), Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oko,
            i,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// The Royal Scions.
#[test]
fn the_royal_scions_loots_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ROYAL_SCIONS, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .build();
    let scions = s.find_on_battlefield(P0, &THE_ROYAL_SCIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, scions, "Target creature gets");
    let pumped = resolve_top(
        &activate(
            &s,
            P0,
            scions,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&pumped, bears), (Some(4), Some(2)));
    assert!(pumped.has_keyword(bears, Keyword::FirstStrike));
    assert!(pumped.has_keyword(bears, Keyword::Trample));
    let i = ability_index(&s, scions, "Draw a card, then discard");
    let looted = resolve_top(&activate(&s, P0, scions, i, vec![], Payment::default()).unwrap());
    let forest = looted.find_in_hand(P0, &FOREST);
    let looted = choose(
        &looted,
        P0,
        vec![forest.unwrap_or(looted.player(P0).hand[0])],
    );
    assert_eq!(looted.player(P0).hand.len(), 1);
}

#[test]
fn the_royal_scions_ultimate_deals_damage_equal_to_your_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ROYAL_SCIONS])
        .counters(P0, &THE_ROYAL_SCIONS, CounterKind::Loyalty, 3)
        .unknown_library(P0, 6)
        .build();
    let scions = s.find_on_battlefield(P0, &THE_ROYAL_SCIONS).unwrap();
    let i = ability_index(&s, scions, "Draw four cards");
    let s = resolve_top(&activate(&s, P0, scions, i, vec![], Payment::default()).unwrap());
    let s = settle_targets(s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P1).life, 16);
}

/// Ruling (rule 603.12): "If you draw fewer than four cards while resolving
/// the last ability (most likely because a replacement effect has replaced
/// one or more of those draws), its reflexive triggered ability doesn't
/// trigger." Forbidden Crypt replaces every draw.
#[test]
fn the_royal_scions_ultimate_needs_four_cards_drawn() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ROYAL_SCIONS, FORBIDDEN_CRYPT])
        .counters(P0, &THE_ROYAL_SCIONS, CounterKind::Loyalty, 3)
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P0, 6)
        .build();
    let scions = s.find_on_battlefield(P0, &THE_ROYAL_SCIONS).unwrap();
    let i = ability_index(&s, scions, "Draw four cards");
    let mut s = resolve_top(&activate(&s, P0, scions, i, vec![], Payment::default()).unwrap());
    // Each replaced draw returns a Forest.
    for _ in 0..8 {
        let Some(Decision::EffectChoice { .. }) = &s.pending else {
            break;
        };
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        s = choose(&s, P0, vec![forest]);
    }
    assert_eq!(s.player(P0).hand.len(), 4, "four Forests returned");
    assert_eq!(s.player(P0).library.len(), 6, "nothing drawn");
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "no reflexive trigger"
    );
}

/// Savvy Hunter.
#[test]
fn savvy_hunter_makes_food_when_attacking_and_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVVY_HUNTER])
        .build();
    let hunter = s.find_on_battlefield(P0, &SAVVY_HUNTER).unwrap();
    let s = attack(&s, P0, &[hunter], P1);
    let s = settle_targets(s, vec![]);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    // Blocking: P1's turn, P0's Hunter blocks.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVVY_HUNTER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hunter = s.find_on_battlefield(P1, &SAVVY_HUNTER).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, hunter, bears);
    let s = settle_targets(s, vec![]);
    assert_eq!(count_named(&s, P1, "Food Token"), 1);
}

#[test]
fn savvy_hunter_sacrifices_two_foods_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVVY_HUNTER])
        .permanent(P0, food())
        .permanent(P0, food())
        .permanent(P0, food())
        .unknown_library(P0, 3)
        .build();
    let hunter = s.find_on_battlefield(P0, &SAVVY_HUNTER).unwrap();
    let foods: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, hunter, "Draw a card");
    let pay = |n: usize| Payment {
        additional: foods[..n]
            .iter()
            .map(|f| AdditionalCost::Sacrifice(*f))
            .collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, hunter, i, vec![], pay(1)).is_err());
    let s = resolve_top(&activate(&s, P0, hunter, i, vec![], pay(2)).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Shinechaser.
#[test]
fn shinechaser_grows_for_an_artifact_and_for_an_enchantment() {
    for (extra, expected) in [
        (vec![], 1),
        (vec![SOL_RING], 2),
        (vec![RULE_OF_LAW], 2),
        (vec![SOL_RING, RULE_OF_LAW], 3),
    ] {
        let mut field = vec![SHINECHASER];
        field.extend(extra);
        let s = Scenario::new().battlefield(P0, &field).build();
        let chaser = s.find_on_battlefield(P0, &SHINECHASER).unwrap();
        assert_eq!(pt(&s, chaser), (Some(expected), Some(expected)));
        assert!(s.has_keyword(chaser, Keyword::Flying));
        assert!(s.has_keyword(chaser, Keyword::Vigilance));
    }
    // The opponent's artifact doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[SHINECHASER])
        .battlefield(P1, &[SOL_RING])
        .build();
    let chaser = s.find_on_battlefield(P0, &SHINECHASER).unwrap();
    assert_eq!(pt(&s, chaser), (Some(1), Some(1)));
}

/// Steelclaw Lance: "Equip Knight {1}. Equip {3}."
#[test]
fn steelclaw_lance_equips_knights_cheaply() {
    let s = Scenario::new()
        .battlefield(P0, &[STEELCLAW_LANCE, YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let lance = s.find_on_battlefield(P0, &STEELCLAW_LANCE).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let quality = ability_where(&s, lance, |a| matches!(a, Ability::EquipQuality { .. }));
    let plain = ability_where(&s, lance, |a| matches!(a, Ability::Equip(_)));
    // {1} for a Knight, but not for a Bear.
    assert!(
        activate(
            &s,
            P0,
            lance,
            quality,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let on_knight = resolve_top(
        &activate(
            &s,
            P0,
            lance,
            quality,
            vec![Target::Object(knight)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&on_knight, knight), (Some(4), Some(3)));
    assert_eq!(on_knight.player(P0).mana_pool.total(), 3);
    // {3} for anything.
    let on_bears = resolve_top(
        &activate(
            &s,
            P0,
            lance,
            plain,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&on_bears, bears), (Some(4), Some(4)));
    assert_eq!(on_bears.player(P0).mana_pool.total(), 1);
}

/// Stormfist Crusader.
#[test]
fn stormfist_crusader_gives_everyone_a_card_and_a_loss_of_life() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[STORMFIST_CRUSADER])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let (h0, h1) = (s.player(P0).hand.len(), s.player(P1).hand.len());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), h0 + 1);
    assert_eq!(s.player(P1).hand.len(), h1 + 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    let crusader = s.find_on_battlefield(P0, &STORMFIST_CRUSADER).unwrap();
    assert!(s.has_keyword(crusader, Keyword::Menace));
}

#[test]
fn stormfist_crusader_triggers_only_on_your_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::End)
        .battlefield(P0, &[STORMFIST_CRUSADER])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    // P1's upkeep comes first: no trigger there.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.stack.is_empty());
}

/// Wandermare.
#[test]
fn wandermare_grows_for_adventure_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[CURIOUS_PAIR_TREATS_TO_SHARE, GRIZZLY_BEARS])
        .battlefield(P0, &[WANDERMARE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let mare = s.find_on_battlefield(P0, &WANDERMARE).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a Bear has no Adventure");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, mare), (Some(3), Some(3)));
    let s = cast(
        &s,
        P0,
        &CURIOUS_PAIR_TREATS_TO_SHARE,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, mare), (Some(4), Some(4)));
}

/// Wintermoor Commander.
#[test]
fn wintermoor_commander_s_toughness_counts_your_knights() {
    let s = Scenario::new()
        .battlefield(P0, &[WINTERMOOR_COMMANDER, YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[KNIGHT_OF_THE_KEEP])
        .build();
    let cmdr = s.find_on_battlefield(P0, &WINTERMOOR_COMMANDER).unwrap();
    assert_eq!(pt(&s, cmdr), (Some(2), Some(2)));
    assert!(s.has_keyword(cmdr, Keyword::Deathtouch));
}

#[test]
fn wintermoor_commander_gives_another_knight_indestructible_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINTERMOOR_COMMANDER, YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .build();
    let cmdr = s.find_on_battlefield(P0, &WINTERMOOR_COMMANDER).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let s = attack(&s, P0, &[cmdr], P1);
    let s = settle_targets(s, vec![Target::Object(knight)]);
    assert!(s.has_keyword(knight, Keyword::Indestructible));
    assert!(!s.has_keyword(cmdr, Keyword::Indestructible));
}

fn hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

/// Arcanist's Owl: "Flying. When this creature enters, look at the top four
/// cards of your library. You may reveal an artifact or enchantment card from
/// among them and put it into your hand. Put the rest on the bottom of your
/// library in a random order."
#[test]
fn arcanists_owl_takes_an_artifact_or_enchantment_from_the_top_four() {
    for take in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[ARCANISTS_OWL])
            .library(P0, &[SOL_RING, BEAR_CUB, ISLAND, PROPAGANDA, MIND_STONE])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &ARCANISTS_OWL, vec![], Payment::from_pool()));
        let owl = s.find_on_battlefield(P0, &ARCANISTS_OWL).unwrap();
        assert!(s.has_keyword(owl, Keyword::Flying));
        let s = resolve_top(&s);
        let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
        let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![cub]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a creature isn't an artifact or enchantment"
        );
        let s = choose(&s, P0, if take { vec![ring] } else { vec![] });
        assert_eq!(hand_has(&s, P0, &SOL_RING), take);
        // The fifth card stays on top of the rest.
        assert_eq!(s.player(P0).library.len(), if take { 4 } else { 5 });
        assert_eq!(
            s.player(P0).library.first(),
            find_in_library(&s, P0, &MIND_STONE).as_ref()
        );
    }
}

/// Covetous Urge: "Target opponent reveals their hand. You choose a nonland
/// card from that player's graveyard or hand and exile it. You may cast that
/// card for as long as it remains exiled, and you may spend mana as though it
/// were mana of any color to cast that spell."
#[test]
fn covetous_urge_exiles_a_nonland_card_you_may_cast_with_any_mana() {
    let s = Scenario::new()
        .hand(P0, &[COVETOUS_URGE])
        .hand(P1, &[ISLAND, SERRA_ANGEL])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COVETOUS_URGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no lands"
    );
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17, "cast with blue mana");
}

/// Deathless Knight: "Haste. When you gain life for the first time each turn,
/// return this card from your graveyard to your hand."
#[test]
fn deathless_knight_returns_when_you_first_gain_life_each_turn() {
    let s = Scenario::new()
        .graveyard(P0, &[DEATHLESS_KNIGHT])
        .battlefield(P0, &[GOLDEN_EGG])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let egg = s.find_on_battlefield(P0, &GOLDEN_EGG).unwrap();
    let index = ability_index(&s, egg, "You gain 3 life");
    let s = activate(&s, P0, egg, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = if hand_has(&s, P0, &DEATHLESS_KNIGHT) {
        s
    } else {
        resolve_top(&s)
    };
    assert!(hand_has(&s, P0, &DEATHLESS_KNIGHT));
    assert!(s.find_in_graveyard(P0, &DEATHLESS_KNIGHT).is_none());
}

#[test]
fn deathless_knight_has_haste() {
    let s = Scenario::new().battlefield(P0, &[DEATHLESS_KNIGHT]).build();
    let knight = s.find_on_battlefield(P0, &DEATHLESS_KNIGHT).unwrap();
    assert!(s.has_keyword(knight, Keyword::Haste));
}

/// Elite Headhunter: "Menace. {B/R}{B/R}{B/R}, Sacrifice another creature or
/// an artifact: This creature deals 2 damage to target creature or
/// planeswalker."
#[test]
fn elite_headhunter_sacrifices_another_creature_or_artifact_to_deal_two() {
    for fodder in [BEAR_CUB, SOL_RING] {
        let s = Scenario::new()
            .battlefield(P0, &[ELITE_HEADHUNTER, ISLAND])
            .battlefield(P0, std::slice::from_ref(&fodder))
            .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Red, 1)
            .build();
        let hunter = s.find_on_battlefield(P0, &ELITE_HEADHUNTER).unwrap();
        let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
        let fodder_id = s.find_on_battlefield(P0, &fodder).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
        assert!(s.has_keyword(hunter, Keyword::Menace));
        let index = ability_index(&s, hunter, "2 damage");
        let sac = |id: ObjectId, target: ObjectId| {
            activate(
                &s,
                P0,
                hunter,
                index,
                vec![Target::Object(target)],
                Payment {
                    additional: vec![AdditionalCost::Sacrifice(id)],
                    ..Payment::from_pool()
                },
            )
        };
        assert!(
            sac(island, angel).is_err(),
            "a land isn't a creature or artifact"
        );
        assert!(sac(hunter, angel).is_err(), "another");
        assert!(sac(fodder_id, ring).is_err(), "a creature or planeswalker");
        let s = resolve_top(&sac(fodder_id, angel).unwrap());
        assert_eq!(s.object(angel).unwrap().damage, 2);
        assert!(s.find_on_battlefield(P0, &fodder).is_none());
    }
}

/// Fireborn Knight: "Double strike. {R/W}{R/W}{R/W}{R/W}: This creature gets
/// +1/+1 until end of turn."
#[test]
fn fireborn_knight_has_double_strike_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREBORN_KNIGHT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let knight = s.find_on_battlefield(P0, &FIREBORN_KNIGHT).unwrap();
    assert!(s.has_keyword(knight, Keyword::DoubleStrike));
    let index = ability_index(&s, knight, "+1/+1");
    let s = resolve_top(&activate(&s, P0, knight, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(3), Some(4)));
}

/// Loch Dragon: "Flying. Whenever this creature enters or attacks, you may
/// discard a card. If you do, draw a card."
#[test]
fn loch_dragon_loots_when_it_enters_and_attacks() {
    for discard in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[LOCH_DRAGON, ISLAND])
            .library(P0, &[BEAR_CUB, BEAR_CUB])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &LOCH_DRAGON, vec![], Payment::from_pool()));
        let dragon = s.find_on_battlefield(P0, &LOCH_DRAGON).unwrap();
        assert!(s.has_keyword(dragon, Keyword::Flying));
        let s = resolve_top(&s);
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        let s = choose(&s, P0, if discard { vec![island] } else { vec![] });
        assert_eq!(s.find_in_graveyard(P0, &ISLAND).is_some(), discard);
        assert_eq!(
            hand_has(&s, P0, &BEAR_CUB),
            discard,
            "draw only if discarded"
        );
    }
}

#[test]
fn loch_dragon_loots_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCH_DRAGON])
        .hand(P0, &[ISLAND])
        .library(P0, &[BEAR_CUB, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let dragon = s.find_on_battlefield(P0, &LOCH_DRAGON).unwrap();
    let s = attack(&s, P0, &[dragon], P1);
    let s = resolve_top(&s);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(hand_has(&s, P0, &BEAR_CUB));
}

/// Oakhame Ranger: "{T}: Creatures you control get +1/+1 until end of turn."
/// Bring Back: "Create two 1/1 white Human creature tokens."
#[test]
fn oakhame_ranger_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[OAKHAME_RANGER_BRING_BACK, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let ranger = s
        .find_on_battlefield(P0, &OAKHAME_RANGER_BRING_BACK)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, ranger, "+1/+1");
    let s = resolve_top(&activate(&s, P0, ranger, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(ranger), Some(3));
    assert_eq!(s.power(angel), Some(4));
}

#[test]
fn bring_back_makes_two_humans() {
    let s = Scenario::new()
        .hand(P0, &[OAKHAME_RANGER_BRING_BACK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &OAKHAME_RANGER_BRING_BACK).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let humans = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Human Token")
        .count();
    assert_eq!(humans, 2);
    let ranger = exiled(&s, &OAKHAME_RANGER_BRING_BACK);
    assert_eq!(s.object(ranger).unwrap().on_adventure, Some(P0));
}

/// Rampart Smasher: "This creature can't be blocked by Knights or Walls."
#[test]
fn rampart_smasher_cant_be_blocked_by_knights_or_walls() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMPART_SMASHER])
        .battlefield(P1, &[YOUTHFUL_KNIGHT, CRASHING_DRAWBRIDGE, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let smasher = s.find_on_battlefield(P0, &RAMPART_SMASHER).unwrap();
    let knight = s.find_on_battlefield(P1, &YOUTHFUL_KNIGHT).unwrap();
    let wall = s.find_on_battlefield(P1, &CRASHING_DRAWBRIDGE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[smasher], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    for blocker in [knight, wall] {
        let attempt = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: smasher,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert!(attempt.is_err(), "a Knight or a Wall");
    }
    let s = block(&s, P1, cub, smasher);
    assert!(s.object(cub).is_some());
}

/// Resolute Rider: lifelink for {W/B}{W/B}, indestructible for three.
#[test]
fn resolute_rider_gains_lifelink_or_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[RESOLUTE_RIDER])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let rider = s.find_on_battlefield(P0, &RESOLUTE_RIDER).unwrap();
    let life = ability_index(&s, rider, "lifelink");
    let indestructible = ability_index(&s, rider, "indestructible");
    assert!(!s.has_keyword(rider, Keyword::Lifelink));
    let s = resolve_top(&activate(&s, P0, rider, life, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(rider, Keyword::Lifelink));
    assert!(!s.has_keyword(rider, Keyword::Indestructible));
    let s = resolve_top(
        &activate(&s, P0, rider, indestructible, vec![], Payment::from_pool()).unwrap(),
    );
    assert!(s.has_keyword(rider, Keyword::Indestructible));
}

/// Thunderous Snapper: "Whenever you cast a spell with mana value 5 or
/// greater, draw a card."
#[test]
fn thunderous_snapper_draws_for_big_spells_only() {
    for (spell, mana, draws) in [
        (SERRA_ANGEL, ManaType::White, true),
        (SAVANNAH_LIONS, ManaType::White, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[THUNDEROUS_SNAPPER])
            .hand(P0, std::slice::from_ref(&spell))
            .unknown_library(P0, 3)
            .mana(P0, mana, 5)
            .build();
        let s = cast(&s, P0, &spell, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), if draws { 2 } else { 1 });
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), usize::from(draws));
    }
}

/// Oko, the Trickster.
#[test]
fn oko_the_trickster_plus_one_puts_two_counters_on_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[OKO_THE_TRICKSTER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let oko = s.find_on_battlefield(P0, &OKO_THE_TRICKSTER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, oko, "two +1/+1 counters");
    assert!(
        activate(
            &s,
            P0,
            oko,
            index,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    let with_none = resolve_top(
        &activate(
            &s,
            P0,
            oko,
            index,
            vec![Target::Unchosen],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(with_none.power(cub), Some(2));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oko,
            index,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert_eq!(s.object(oko).unwrap().counter(&CounterKind::Loyalty), 5);
}

#[test]
fn oko_the_trickster_becomes_a_copy_of_your_creature_and_takes_no_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[OKO_THE_TRICKSTER, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let oko = s.find_on_battlefield(P0, &OKO_THE_TRICKSTER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, oko, "becomes a copy");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oko,
            index,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    let c = s.characteristics(oko).unwrap();
    assert_eq!(c.name, "Serra Angel");
    assert_eq!((s.power(oko), s.toughness(oko)), (Some(4), Some(4)));
    // Damage dealt to him this turn is prevented.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(oko)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(oko).unwrap().damage, 0);
}

#[test]
fn oko_the_trickster_minus_seven_makes_your_creatures_ten_ten_tramplers() {
    let s = Scenario::new()
        .battlefield(P0, &[OKO_THE_TRICKSTER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &OKO_THE_TRICKSTER, CounterKind::Loyalty, 3)
        .build();
    let oko = s.find_on_battlefield(P0, &OKO_THE_TRICKSTER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, oko, "10/10");
    let s = resolve_top(&activate(&s, P0, oko, index, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(10), Some(10)));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert_eq!(s.power(angel), Some(4), "only your creatures");
}

/// Oko's Hospitality: "Creatures you control have base power and toughness
/// 3/3 until end of turn. You may search your library and/or graveyard for a
/// card named Oko, the Trickster ..."
#[test]
fn okos_hospitality_makes_creatures_three_three_and_may_fetch_oko() {
    let s = Scenario::new()
        .hand(P0, &[OKOS_HOSPITALITY])
        .battlefield(P0, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[OKO_THE_TRICKSTER])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OKOS_HOSPITALITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(3)));
    assert_eq!(s.power(theirs), Some(4));
    let s = option(&option(&s, P0, 1), P0, 1); // yes; the graveyard
    let oko = s.find_in_graveyard(P0, &OKO_THE_TRICKSTER).unwrap();
    let s = choose(&s, P0, vec![oko]);
    assert!(hand_has(&s, P0, &OKO_THE_TRICKSTER));
}

/// Alela, Artful Provocateur.
#[test]
fn alela_pumps_your_other_flyers_and_makes_faeries_for_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[ALELA_ARTFUL_PROVOCATEUR, SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SOL_RING, PROPAGANDA, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let alela = s
        .find_on_battlefield(P0, &ALELA_ARTFUL_PROVOCATEUR)
        .unwrap();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    for k in [Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink] {
        assert!(s.has_keyword(alela, k));
    }
    assert_eq!(s.power(alela), Some(2), "other creatures only");
    assert_eq!(s.power(mine), Some(5));
    assert_eq!(s.power(cub), Some(2));
    assert_eq!(s.power(theirs), Some(4));
    // A creature spell makes no Faerie.
    let creature = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1);
    // An artifact does.
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    let faerie = s.find_on_battlefield_named(P0, "Faerie Token").unwrap();
    assert_eq!(s.power(faerie), Some(2), "1/1 plus Alela's +1/+0");
    // So does an enchantment.
    let s = cast(&s, P0, &PROPAGANDA, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
}

/// Banish into Fable.
#[test]
fn banish_into_fable_bounces_and_makes_a_knight() {
    let s = Scenario::new()
        .hand(P0, &[BANISH_INTO_FABLE])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BANISH_INTO_FABLE,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland"
    );
    let s = cast(
        &s,
        P0,
        &BANISH_INTO_FABLE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the copy trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.stack.len(),
        1,
        "nothing to copy: no artifact or enchantment"
    );
    let s = resolve_top(&s);
    assert!(hand_has(&s, P1, &SERRA_ANGEL));
    let knight = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(2), Some(2)));
}

#[test]
fn banish_into_fable_copies_for_an_artifact_and_for_an_enchantment() {
    for (battlefield, copies) in [(vec![SOL_RING], 1usize), (vec![SOL_RING, PROPAGANDA], 2)] {
        let s = Scenario::new()
            .hand(P0, &[BANISH_INTO_FABLE])
            .battlefield(P0, &battlefield)
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::White, 3)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = cast(
            &s,
            P0,
            &BANISH_INTO_FABLE,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        );
        // The trigger resolves; each copy may get new targets: keep the old ones.
        let mut s = resolve_top(&s);
        while let Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { current, .. },
            ..
        }) = s.pending.clone()
        {
            s = choose_targets(&s, P0, current);
        }
        assert_eq!(s.stack.len(), 1 + copies, "the spell and {copies} copies");
        // The copies resolve first; the last one bounces the Angel, so the
        // others and the original have no legal target left.
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert!(hand_has(&s, P1, &SERRA_ANGEL));
    }
}

#[test]
fn chulane_draws_and_may_put_a_land_onto_the_battlefield_when_you_cast_a_creature() {
    for put in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[CHULANE_TELLER_OF_TALES])
            .hand(P0, &[SAVANNAH_LIONS])
            .library(P0, &[ISLAND, BEAR_CUB])
            .mana(P0, ManaType::White, 1)
            .build();
        let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        let s = choose(&s, P0, if put { vec![island] } else { vec![] });
        assert_eq!(s.find_on_battlefield(P0, &ISLAND).is_some(), put);
    }
}

#[test]
fn chulane_bounces_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[CHULANE_TELLER_OF_TALES, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let chulane = s.find_on_battlefield(P0, &CHULANE_TELLER_OF_TALES).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(chulane, Keyword::Vigilance));
    let index = ability_index(&s, chulane, "Return target creature");
    assert!(
        activate(
            &s,
            P0,
            chulane,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            chulane,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(hand_has(&s, P0, &BEAR_CUB));
}

/// Gluttonous Troll.
#[test]
fn gluttonous_troll_makes_a_food_per_opponent() {
    let s = Scenario::new()
        .hand(P0, &[GLUTTONOUS_TROLL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLUTTONOUS_TROLL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let foods = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Food Token")
        .count();
    assert_eq!(foods, 1);
    let troll = s.find_on_battlefield(P0, &GLUTTONOUS_TROLL).unwrap();
    assert!(s.has_keyword(troll, Keyword::Trample));
}

#[test]
fn gluttonous_troll_sacrifices_another_nonland_permanent_for_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GLUTTONOUS_TROLL, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let troll = s.find_on_battlefield(P0, &GLUTTONOUS_TROLL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let index = ability_index(&s, troll, "+2/+2");
    let sac = |id: ObjectId| {
        activate(
            &s,
            P0,
            troll,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(id)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(sac(island).is_err(), "nonland");
    assert!(sac(troll).is_err(), "another");
    let s = resolve_top(&sac(cub).unwrap());
    assert_eq!((s.power(troll), s.toughness(troll)), (Some(5), Some(5)));
}

/// Knights' Charge.
#[test]
fn knights_charge_drains_when_a_knight_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHTS_CHARGE, YOUTHFUL_KNIGHT, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let only_cub = attack(&s, P0, &[cub], P1);
    assert!(only_cub.stack.is_empty());
    let s = attack(&s, P0, &[knight, cub], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn knights_charge_sacrifices_to_return_all_knights_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHTS_CHARGE])
        .graveyard(P0, &[YOUTHFUL_KNIGHT, BEAR_CUB, DEATHLESS_KNIGHT])
        .graveyard(P1, &[YOUTHFUL_KNIGHT])
        .mana(P0, ManaType::White, 7)
        .mana(P0, ManaType::Black, 1)
        .build();
    let charge = s.find_on_battlefield(P0, &KNIGHTS_CHARGE).unwrap();
    let index = ability_index(&s, charge, "Return all Knight");
    let s = resolve_top(&activate(&s, P0, charge, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).is_some());
    assert!(s.find_on_battlefield(P0, &DEATHLESS_KNIGHT).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "not a Knight");
    assert!(
        s.find_in_graveyard(P1, &YOUTHFUL_KNIGHT).is_some(),
        "yours only"
    );
    assert!(s.find_on_battlefield(P0, &KNIGHTS_CHARGE).is_none());
}

/// Korvold, Fae-Cursed King.
#[test]
fn korvold_sacrifices_another_permanent_and_grows_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[KORVOLD_FAE_CURSED_KING])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KORVOLD_FAE_CURSED_KING,
        vec![],
        Payment::from_pool(),
    ));
    let korvold = s.find_on_battlefield(P0, &KORVOLD_FAE_CURSED_KING).unwrap();
    let s = resolve_top(&s);
    // The Bear Cub is the only other permanent: sacrificed at once.
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(
        s.object(korvold)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Syr Gwyn, Hero of Ashvale.
#[test]
fn syr_gwyn_draws_when_an_equipped_creature_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_GWYN_HERO_OF_ASHVALE, BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &MANTLE_OF_TIDES, P0, &BEAR_CUB)
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let plain = attack(&s, P0, &[lions], P1);
    assert!(plain.stack.is_empty());
    let s = attack(&s, P0, &[cub, lions], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn syr_gwyn_gives_your_equipment_equip_knight_zero() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SYR_GWYN_HERO_OF_ASHVALE,
                BEAR_CUB,
                YOUTHFUL_KNIGHT,
                MANTLE_OF_TIDES,
            ],
        )
        .build();
    let mantle = s.find_on_battlefield(P0, &MANTLE_OF_TIDES).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let equip_free = (0..8)
        .filter(|i| {
            activate(
                &s,
                P0,
                mantle,
                *i,
                vec![Target::Object(knight)],
                Payment::default(),
            )
            .is_ok()
        })
        .count();
    assert!(
        equip_free >= 1,
        "equip Knight {{0}} on a Knight for no mana"
    );
    let equip_cub_free = (0..8)
        .filter(|i| {
            activate(
                &s,
                P0,
                mantle,
                *i,
                vec![Target::Object(cub)],
                Payment::default(),
            )
            .is_ok()
        })
        .count();
    assert_eq!(
        equip_cub_free, 0,
        "not a Knight, and the printed equip costs {{3}}"
    );
}

// ----- Exact wording and rulings -------------------------------------------------------------

/// Deathless Knight: gaining life a second time in a turn doesn't return it,
/// even when the Knight only reached the graveyard after the first gain.
#[test]
fn fx_deathless_knight_ignores_the_second_life_gain_of_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHLESS_KNIGHT, GOLDEN_EGG, GOLDEN_EGG])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let knight = s.find_on_battlefield(P0, &DEATHLESS_KNIGHT).unwrap();
    let eggs = s.find_all_on_battlefield(P0, &GOLDEN_EGG);
    let index = ability_index(&s, eggs[0], "You gain 3 life");
    // The first gain of the turn, with the Knight still on the battlefield.
    let s = activate(&s, P0, eggs[0], index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 2);
    // Then the Knight dies, and the second gain doesn't bring it back.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DEATHLESS_KNIGHT).is_some());
    let mut s = activate(&s, P0, eggs[1], index, vec![], Payment::from_pool()).unwrap();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 26);
    assert!(s.find_in_graveyard(P0, &DEATHLESS_KNIGHT).is_some());
    assert!(!hand_has(&s, P0, &DEATHLESS_KNIGHT));
}

/// Elite Headhunter: "another" qualifies only the creature, so a Headhunter
/// that has become an artifact can sacrifice itself.
#[test]
fn fx_elite_headhunter_can_sacrifice_itself_when_it_is_an_artifact() {
    let hunter_def = mtg_engine::cards::card(&ELITE_HEADHUNTER)
        .unwrap()
        .also_type(CardType::Artifact);
    let s = Scenario::new()
        .permanent(P0, hunter_def)
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let hunter = s.find_on_battlefield(P0, &ELITE_HEADHUNTER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, hunter, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hunter,
            index,
            vec![Target::Object(angel)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(hunter)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert!(s.find_in_graveyard(P0, &ELITE_HEADHUNTER).is_some());
}

/// Wintermoor Commander: "another target Knight you control" is neither
/// itself nor an opponent's Knight.
#[test]
fn fx_wintermoor_commander_targets_only_another_knight_you_control() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINTERMOOR_COMMANDER, YOUTHFUL_KNIGHT])
        .battlefield(P1, &[KNIGHT_OF_THE_KEEP])
        .build();
    let cmdr = s.find_on_battlefield(P0, &WINTERMOOR_COMMANDER).unwrap();
    let theirs = s.find_on_battlefield(P1, &KNIGHT_OF_THE_KEEP).unwrap();
    let s = attack(&s, P0, &[cmdr], P1);
    for bad in [cmdr, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
}

/// Stormfist Crusader: everyone draws, then everyone loses life (rule
/// 608.2e).
#[test]
fn stormfist_crusader_has_everyone_draw_first() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[STORMFIST_CRUSADER])
        .graveyard(P1, &[DARKBLAST])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    // The second player's draw, which dredge may replace.
    assert!(s.pending.is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    let s = option(&s, P1, 0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}
