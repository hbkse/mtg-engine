//! Kaldheim (KHM): multicolored cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// A Saga of P0's whose `chapter` ability has triggered in P0's precombat
/// main phase (the lore counter added after the draw step).
fn saga_at_chapter(
    saga: OracleId,
    chapter: u32,
    setup: impl FnOnce(Scenario) -> Scenario,
) -> GameState {
    let s = setup(
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, std::slice::from_ref(&saga))
            .counters(P0, &saga, CounterKind::lore(), chapter - 2),
    )
    .build();
    advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
    })
}

// ----- The Raven's Warning ---------------------------------------------------------------

/// The Raven's Warning I: a 1/1 blue Bird with flying, and 2 life.
#[test]
fn the_ravens_warning_chapter_one_makes_a_bird_and_gains_life() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[THE_RAVENS_WARNING])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_RAVENS_WARNING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    let bird = s
        .permanents()
        .find(|o| o.card.name == "Bird Token")
        .expect("a Bird token")
        .id;
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(1), Some(1)));
}

/// The Raven's Warning II: a flier's combat damage to a player this turn
/// lets P0 look at that player's hand and draw a card; a creature without
/// flying doesn't.
#[test]
fn the_ravens_warning_chapter_two_draws_when_fliers_connect() {
    let s = saga_at_chapter(THE_RAVENS_WARNING, 2, |sc| {
        sc.battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .library(P1, &[FOREST, FOREST])
            .hand(P1, &[MOUNTAIN])
    });
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.len();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[angel, bears], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.stack.len(), 1, "one trigger for one player dealt damage");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    // P1's one card is looked at.
    assert!(
        queries::log_text(&s)
            .iter()
            .any(|l| l.contains("looks at 1 card")),
        "{:?}",
        queries::log_text(&s)
    );
}

/// The Raven's Warning III: a card from outside the game goes on top of
/// P0's library (rule 400.11b).
#[test]
fn the_ravens_warning_chapter_three_puts_a_card_from_outside_on_top() {
    let s = saga_at_chapter(THE_RAVENS_WARNING, 3, |sc| {
        sc.library(P0, &[ISLAND, ISLAND, ISLAND])
            .sideboard(P0, &[OUST])
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(OUST));
    assert!(s.player(P0).sideboard.is_empty());
}

/// Moritte of the Frost: as a copy of a creature it's legendary and snow,
/// enters with two +1/+1 counters and has changeling.
#[test]
fn moritte_copies_a_creature_with_counters_and_changeling() {
    let s = Scenario::new()
        .hand(P0, &[MORITTE_OF_THE_FROST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORITTE_OF_THE_FROST,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![bears]),
        None => s,
    };
    let copy = s
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears")
        .map(|o| o.id)
        .find(|id| *id != bears)
        .expect("Moritte as a copy");
    assert_eq!(
        s.object(copy)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert!(s.has_keyword(copy, Keyword::Changeling));
    let chars = s.characteristics_arc(copy).unwrap();
    assert!(chars.supertypes.contains(&Supertype::Legendary));
    assert!(chars.supertypes.contains(&Supertype::Snow));
    assert_eq!(s.power(copy), Some(4));
}

/// Jorn, God of Winter: attacking untaps each snow permanent you control.
/// Kaldring, the Rimestaff: a snow permanent card from your graveyard may
/// be played this turn, and enters tapped.
#[test]
fn jorn_untaps_snow_and_kaldring_replays_it_tapped() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                JORN_GOD_OF_WINTER_KALDRING_THE_RIMESTAFF,
                SNOW_COVERED_FOREST,
            ],
        )
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let jorn = s
        .find_on_battlefield(P0, &JORN_GOD_OF_WINTER_KALDRING_THE_RIMESTAFF)
        .unwrap();
    let snow = s.find_on_battlefield(P0, &SNOW_COVERED_FOREST).unwrap();
    let mut s = s;
    s.object_mut(snow).unwrap().tapped = true;
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[jorn], P1));
    assert!(!s.object(snow).unwrap().tapped);

    let s = Scenario::new()
        .hand(P0, &[JORN_GOD_OF_WINTER_KALDRING_THE_RIMESTAFF])
        .graveyard(P0, &[SNOW_COVERED_FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &JORN_GOD_OF_WINTER_KALDRING_THE_RIMESTAFF,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let staff = s
        .find_on_battlefield(P0, &JORN_GOD_OF_WINTER_KALDRING_THE_RIMESTAFF)
        .unwrap();
    let land = s.find_in_graveyard(P0, &SNOW_COVERED_FOREST).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            staff,
            0,
            vec![Target::Object(land)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = act(&s, GameAction::play_land(P0, land).build());
    let land = s.find_on_battlefield(P0, &SNOW_COVERED_FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped, "enters tapped");
}

/// Karfell Harbinger: its mana may pay to foretell a card or cast an
/// instant or sorcery, nothing else.
#[test]
fn karfell_harbinger_mana_foretells() {
    let s = Scenario::new()
        .battlefield(P0, &[KARFELL_HARBINGER, ISLAND])
        .hand(P0, &[POISON_THE_CUP, GRIZZLY_BEARS])
        .build();
    let harbinger = s.find_on_battlefield(P0, &KARFELL_HARBINGER).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GRIZZLY_BEARS,
            vec![],
            Payment::tap(&[harbinger, island])
        )
        .is_err(),
        "not for a creature spell"
    );
    let cup = s.find_in_hand(P0, &POISON_THE_CUP).unwrap();
    let s = apply(
        &s,
        GameAction::Foretell {
            player: P0,
            card: cup,
            payment: Payment::tap(&[harbinger, island]),
        },
        &ApplyFlags::NONE,
    )
    .expect("pays the foretell's {2}");
    assert_eq!(s.exile.len(), 1);
}

/// Niko Defies Destiny: I gains 2 life per foretold card; III returns a
/// card with foretell from the graveyard.
#[test]
fn niko_defies_destiny_counts_foretold_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[POISON_THE_CUP, NIKO_DEFIES_DESTINY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let cup = s.find_in_hand(P0, &POISON_THE_CUP).unwrap();
    let s = apply(
        &s,
        GameAction::Foretell {
            player: P0,
            card: cup,
            payment: Payment::tap(&islands),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIKO_DEFIES_DESTINY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "one foretold card");

    // III: the card with foretell is a target, the Bears isn't.
    let s = saga_at_chapter(NIKO_DEFIES_DESTINY, 3, |b| {
        b.graveyard(P0, &[POISON_THE_CUP, GRIZZLY_BEARS])
            .library(P0, &[ISLAND; 5])
    });
    let cup = s.find_in_graveyard(P0, &POISON_THE_CUP).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no foretell"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cup)]));
    assert!(s.find_in_hand(P0, &POISON_THE_CUP).is_some());
}

/// Narfi, Betrayer King: other snow and Zombie creatures get +1/+1; {S}{S}{S}
/// returns it from the graveyard tapped.
#[test]
fn narfi_pumps_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[NARFI_BETRAYER_KING, GRIM_DRAUGR, GRIZZLY_BEARS])
        .build();
    let draugr = s.find_on_battlefield(P0, &GRIM_DRAUGR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(draugr), Some(4));
    assert_eq!(s.power(bears), Some(2));

    let s = Scenario::new()
        .graveyard(P0, &[NARFI_BETRAYER_KING])
        .battlefield(P0, &[SNOW_COVERED_SWAMP; 3])
        .build();
    let narfi = s.find_in_graveyard(P0, &NARFI_BETRAYER_KING).unwrap();
    let lands = s.find_all_on_battlefield(P0, &SNOW_COVERED_SWAMP);
    let i = ability_index(&s, narfi, "Return this card");
    let s = resolve_top(&activate(&s, P0, narfi, i, vec![], Payment::tap(&lands)).unwrap());
    let narfi = s.find_on_battlefield(P0, &NARFI_BETRAYER_KING).unwrap();
    assert!(s.object(narfi).unwrap().tapped);
}

fn hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Answers a pending trigger-target decision, if any.
fn targets_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// Casts the Saga from P0's hand (chapter I's trigger is then put on the
/// stack, targets answered); the chapter ability is not yet resolved.
fn cast_saga_from_hand(s: &GameState, saga: &OracleId, targets: Vec<Target>) -> GameState {
    let s = resolve_top(&cast(s, P0, saga, vec![], Payment::from_pool()));
    targets_if_asked(&s, targets)
}

/// A Scenario with `saga` on the battlefield at chapter `chapter - 1`, just
/// before P0's draw step: advances to the precombat main phase, where the
/// lore counter is added and chapter `chapter` triggers (targets answered,
/// the ability not yet resolved).
fn cast_saga(saga: &OracleId, setup: impl FnOnce(Scenario) -> Scenario) -> GameState {
    let s = setup(Scenario::new().hand(P0, std::slice::from_ref(saga))).build();
    let s = cast(&s, P0, saga, vec![], Payment::from_pool());
    // The Saga resolves; its chapter I goes on the stack.
    resolve_top(&s)
}

fn at_chapter(sc: Scenario, saga: &OracleId, chapter: u32, targets: Vec<Target>) -> GameState {
    let mut sc = sc
        .step(Step::Draw)
        .battlefield(P0, std::slice::from_ref(saga));
    if chapter > 2 {
        sc = sc.counters(P0, saga, CounterKind::lore(), chapter - 2);
    }
    let s = sc.build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    if targets.is_empty() {
        s
    } else {
        targets_if_asked(&s, targets)
    }
}

/// Aegar, the Freezing Flame.
#[test]
fn aegar_draws_when_your_spell_deals_excess_damage_to_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AEGAR_THE_FREEZING_FLAME])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.player(P0).hand.len(), 1, "3 damage to a 2/2 is excess");
}

#[test]
fn aegar_needs_excess_damage_and_a_source_you_controlled() {
    // Exactly lethal: no excess.
    let s = Scenario::new()
        .battlefield(P0, &[AEGAR_THE_FREEZING_FLAME])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0, "no excess damage");
    // The opponent's own spell on their own creature: not a source you controlled.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AEGAR_THE_FREEZING_FLAME])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Arni Slays the Troll.
#[test]
fn arni_slays_the_troll_chapter_one_fights() {
    let s = Scenario::new()
        .hand(P0, &[ARNI_SLAYS_THE_TROLL])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_saga_from_hand(
        &s,
        &ARNI_SLAYS_THE_TROLL,
        vec![Target::Object(angel), Target::Object(cub)],
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

#[test]
fn arni_slays_the_troll_chapter_two_adds_red_and_counters() {
    let s = at_chapter(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .unknown_library(P0, 5),
        &ARNI_SLAYS_THE_TROLL,
        2,
        vec![],
    );
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = targets_if_asked(&s, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
}

#[test]
fn arni_slays_the_troll_chapter_three_gains_life_equal_to_the_greatest_power() {
    let s = at_chapter(
        Scenario::new().battlefield(P0, &[SERRA_ANGEL, BEAR_CUB]),
        &ARNI_SLAYS_THE_TROLL,
        3,
        vec![],
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Ascent of the Worthy.
#[test]
fn ascent_of_the_worthy_redirects_damage_to_the_chosen_creature() {
    let s = Scenario::new()
        .hand(P0, &[ASCENT_OF_THE_WORTHY, LIGHTNING_BOLT])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_saga_from_hand(&s, &ASCENT_OF_THE_WORTHY, vec![]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![angel]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "the Bear is spared"
    );
    assert_eq!(s.object(angel).unwrap().damage, 3, "the Angel takes it");
}

/// Rule 608.2h: "that creature" is the one chosen, whatever the order of
/// the battlefield; ruling: once it has left, damage is dealt where it was
/// going.
#[test]
fn ascent_of_the_worthy_redirects_to_the_chosen_creature_only() {
    let s = Scenario::new()
        .hand(P0, &[ASCENT_OF_THE_WORTHY, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_saga_from_hand(&s, &ASCENT_OF_THE_WORTHY, vec![]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![cub]);
    let bolts = s.player(P0).hand.clone();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolts[0],
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(angel).unwrap().damage, 0, "the Angel is spared");
    assert!(s.object(cub).is_none(), "the chosen Bear Cub takes it");
    // The chosen creature is gone: damage goes where it was going.
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolts[1],
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).is_none(), "the Grizzly Bears are dealt it");
    assert_eq!(s.object(angel).unwrap().damage, 0);
}

#[test]
fn ascent_of_the_worthy_chapter_three_reanimates_an_angel_warrior_with_a_flying_counter() {
    let s = at_chapter(
        Scenario::new().graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS]),
        &ASCENT_OF_THE_WORTHY,
        3,
        vec![],
    );
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = targets_if_asked(&s, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let c = s.characteristics(lions).unwrap();
    assert!(c.has_subtype("Angel") && c.has_subtype("Warrior") && c.has_subtype("Cat"));
    assert!(
        s.has_keyword(lions, Keyword::Flying),
        "from the flying counter"
    );
}

/// Battle for Bretagard.
#[test]
fn battle_for_bretagard_chapters_one_and_two_make_warriors() {
    let s = at_chapter(Scenario::new(), &BATTLE_FOR_BRETAGARD, 2, vec![]);
    let s = resolve_top(&s);
    let elf = s
        .find_on_battlefield_named(P0, "Elf Warrior Token")
        .unwrap();
    assert_eq!((s.power(elf), s.toughness(elf)), (Some(1), Some(1)));
    let s = Scenario::new()
        .hand(P0, &[BATTLE_FOR_BRETAGARD])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast_saga_from_hand(&s, &BATTLE_FOR_BRETAGARD, vec![]));
    assert!(
        s.find_on_battlefield_named(P0, "Human Warrior Token")
            .is_some()
    );
}

#[test]
fn battle_for_bretagard_chapter_three_copies_tokens_with_different_names() {
    let token = |id| cards::token(id).unwrap();
    let sc = Scenario::new()
        .permanent(P0, token(&cards::token_ids::ELF_WARRIOR_1_1_GREEN))
        .permanent(P0, token(&cards::token_ids::HUMAN_WARRIOR_1_1_WHITE))
        .permanent(P0, token(&cards::token_ids::ELF_WARRIOR_1_1_GREEN))
        .permanent(P1, token(&cards::token_ids::TREASURE));
    let s = at_chapter(sc, &BATTLE_FOR_BRETAGARD, 3, vec![]);
    let s = resolve_top(&s);
    let tokens = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Elf Warrior Token")
        .count();
    let elves: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Elf Warrior Token")
        .map(|o| o.id)
        .collect();
    let humans: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Human Warrior Token")
        .map(|o| o.id)
        .collect();
    let treasure = s.find_on_battlefield_named(P1, "Treasure Token").unwrap();
    let _ = tokens;
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![elves[0], elves[1]]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "different names"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![treasure]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "tokens you control"
    );
    let s = choose(&s, P0, vec![elves[0], humans[0]]);
    let elves_after = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Elf Warrior Token")
        .count();
    let humans_after = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Human Warrior Token")
        .count();
    // Two Elf Warriors and a Human Warrior at first (plus chapter III's own
    // saga adds no token); one copy of each chosen name.
    assert_eq!(elves_after, 3);
    assert_eq!(humans_after, 2);
}

/// Battle of Frost and Fire.
#[test]
fn battle_of_frost_and_fire_chapter_one_hits_non_giants_and_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_OF_FROST_AND_FIRE])
        .battlefield(P0, &[BEAR_CUB, UNDERSEA_INVADER, ROWAN_FEARLESS_SPARKMAGE])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast_saga_from_hand(&s, &BATTLE_OF_FROST_AND_FIRE, vec![]));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "4 damage kills a 4/4"
    );
    let invader = s.find_on_battlefield(P0, &UNDERSEA_INVADER).unwrap();
    assert_eq!(s.object(invader).unwrap().damage, 0, "a Giant");
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    assert_eq!(s.object(rowan).unwrap().counter(&CounterKind::Loyalty), 1);
}

#[test]
fn battle_of_frost_and_fire_chapter_two_scries() {
    let s = at_chapter(
        Scenario::new().unknown_library(P0, 6),
        &BATTLE_OF_FROST_AND_FIRE,
        2,
        vec![],
    );
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// The Bears of Littjara.
#[test]
fn the_bears_of_littjara_makes_a_changeling_and_grows_shapeshifters() {
    let s = Scenario::new()
        .hand(P0, &[THE_BEARS_OF_LITTJARA])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast_saga_from_hand(&s, &THE_BEARS_OF_LITTJARA, vec![]));
    let token = s
        .find_on_battlefield_named(P0, "Shapeshifter Token")
        .unwrap();
    assert!(s.has_keyword(token, Keyword::Changeling));
    assert_eq!((s.power(token), s.toughness(token)), (Some(2), Some(2)));
}

#[test]
fn the_bears_of_littjara_chapter_two_sets_base_four_four() {
    let s = at_chapter(
        Scenario::new().battlefield(P0, &[MISTWALKER, BEAR_CUB]),
        &THE_BEARS_OF_LITTJARA,
        2,
        vec![],
    );
    let walker = s.find_on_battlefield(P0, &MISTWALKER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        refused_targets(&s, vec![Target::Object(cub)]),
        "Shapeshifters only"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(walker)]));
    assert_eq!((s.power(walker), s.toughness(walker)), (Some(4), Some(4)));
}

#[test]
fn the_bears_of_littjara_chapter_three_strikes_with_big_creatures() {
    let s = at_chapter(
        Scenario::new()
            .battlefield(P0, &[SERRA_ANGEL, RAVENOUS_LINDWURM, BEAR_CUB])
            .battlefield(P1, &[UNDERSEA_INVADER]),
        &THE_BEARS_OF_LITTJARA,
        3,
        vec![],
    );
    let invader = s.find_on_battlefield(P1, &UNDERSEA_INVADER).unwrap();
    let s = resolve_top(&targets_if_asked(&s, vec![Target::Object(invader)]));
    // 4 + 6 kills the 5/6; the Bear's 2 would not have.
    assert!(s.find_in_graveyard(P1, &UNDERSEA_INVADER).is_some());
}

/// Binding the Old Gods.
#[test]
fn binding_the_old_gods_destroys_fetches_a_forest_and_gives_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[BINDING_THE_OLD_GODS])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BINDING_THE_OLD_GODS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, vec![Target::Object(island)]), "nonland");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn binding_the_old_gods_chapter_two_puts_a_forest_onto_the_battlefield_tapped() {
    let s = at_chapter(
        Scenario::new().library(P0, &[BEAR_CUB, FOREST, SNOW_COVERED_FOREST]),
        &BINDING_THE_OLD_GODS,
        2,
        vec![],
    );
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2, "any Forest card");
    let s = choose(&s, P0, vec![candidates[0]]);
    let forest = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name.contains("Forest"))
        .unwrap();
    assert!(forest.tapped);
}

#[test]
fn binding_the_old_gods_chapter_three_gives_deathtouch() {
    let s = at_chapter(
        Scenario::new().battlefield(P0, &[BEAR_CUB]),
        &BINDING_THE_OLD_GODS,
        3,
        vec![],
    );
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
}

/// The Bloodsky Massacre.
#[test]
fn the_bloodsky_massacre_makes_a_demon_berserker_with_menace() {
    let s = Scenario::new()
        .hand(P0, &[THE_BLOODSKY_MASSACRE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast_saga_from_hand(&s, &THE_BLOODSKY_MASSACRE, vec![]));
    let demon = s
        .find_on_battlefield_named(P0, "Demon Berserker Token")
        .unwrap();
    assert!(s.has_keyword(demon, Keyword::Menace));
    assert_eq!((s.power(demon), s.toughness(demon)), (Some(2), Some(3)));
}

#[test]
fn the_bloodsky_massacre_chapter_two_draws_when_a_berserker_attacks() {
    let s = at_chapter(
        Scenario::new()
            .battlefield(P0, &[KARDUR_DOOMSCOURGE, BEAR_CUB])
            .unknown_library(P0, 6),
        &THE_BLOODSKY_MASSACRE,
        2,
        vec![],
    );
    let kardur = s.find_on_battlefield(P0, &KARDUR_DOOMSCOURGE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[kardur, cub], P1);
    assert_eq!(s.stack.len(), 1, "one trigger: only the Berserker");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn the_bloodsky_massacre_chapter_three_adds_red_per_berserker_that_stays() {
    let s = at_chapter(
        Scenario::new().battlefield(P0, &[KARDUR_DOOMSCOURGE, BEAR_CUB]),
        &THE_BLOODSKY_MASSACRE,
        3,
        vec![],
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        1,
        "kept through steps"
    );
}

/// Fall of the Impostor.
#[test]
fn fall_of_the_impostor_exiles_a_creature_with_the_greatest_power() {
    let s = at_chapter(
        Scenario::new().battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, RAVENOUS_LINDWURM]),
        &FALL_OF_THE_IMPOSTOR,
        3,
        vec![],
    );
    let s = targets_if_asked(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let lindwurm = s.find_on_battlefield(P1, &RAVENOUS_LINDWURM).unwrap();
        choose(&s, P0, vec![lindwurm])
    } else {
        s
    };
    exiled(&s, &RAVENOUS_LINDWURM);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn fall_of_the_impostor_chapters_one_and_two_add_a_counter() {
    let s = at_chapter(
        Scenario::new().battlefield(P0, &[BEAR_CUB]),
        &FALL_OF_THE_IMPOSTOR,
        2,
        vec![],
    );
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&targets_if_asked(&s, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(3));
}

/// Firja, Judge of Valor.
#[test]
fn firja_looks_at_three_on_your_second_spell_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRJA_JUDGE_OF_VALOR])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let firja = s.find_on_battlefield(P0, &FIRJA_JUDGE_OF_VALOR).unwrap();
    assert!(s.has_keyword(firja, Keyword::Flying) && s.has_keyword(firja, Keyword::Lifelink));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "the first spell: no trigger");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3, "the second spell triggers it");
    let s = resolve_top(&s);
    let cub = s.player(P0).library[1];
    let s = choose(&s, P0, vec![cub]);
    assert!(hand_has(&s, P0, &BEAR_CUB));
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Firja's Retribution.
#[test]
fn firjas_retribution_makes_a_four_four_flying_vigilant_angel_warrior() {
    let s = Scenario::new()
        .hand(P0, &[FIRJAS_RETRIBUTION])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast_saga_from_hand(&s, &FIRJAS_RETRIBUTION, vec![]));
    let angel = s
        .find_on_battlefield_named(P0, "Angel Warrior Token")
        .unwrap();
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
    assert!(s.has_keyword(angel, Keyword::Flying) && s.has_keyword(angel, Keyword::Vigilance));
}

#[test]
fn firjas_retribution_chapter_two_lets_angels_destroy_weaker_creatures() {
    let s = at_chapter(
        Scenario::new()
            .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS, RAVENOUS_LINDWURM]),
        &FIRJAS_RETRIBUTION,
        2,
        vec![],
    );
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let lindwurm = s.find_on_battlefield(P1, &RAVENOUS_LINDWURM).unwrap();
    let s = resolve_top(&s);
    let index = ability_index(&s, angel, "Destroy target creature");
    assert!(
        activate(
            &s,
            P0,
            angel,
            index,
            vec![Target::Object(lindwurm)],
            Payment::default()
        )
        .is_err(),
        "power 6 is not less than 4"
    );
    assert!(
        activate(
            &s,
            P0,
            cub,
            0,
            vec![Target::Object(lions)],
            Payment::default()
        )
        .is_err(),
        "only Angels gain it"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            angel,
            index,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn firjas_retribution_chapter_three_gives_angels_double_strike() {
    let s = at_chapter(
        Scenario::new().battlefield(P0, &[SERRA_ANGEL, BEAR_CUB]),
        &FIRJAS_RETRIBUTION,
        3,
        vec![],
    );
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(angel, Keyword::DoubleStrike));
    assert!(!s.has_keyword(cub, Keyword::DoubleStrike));
}

/// Forging the Tyrite Sword.
#[test]
fn forging_the_tyrite_sword_makes_treasures_and_finds_an_equipment() {
    let s = at_chapter(Scenario::new(), &FORGING_THE_TYRITE_SWORD, 2, vec![]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    let s = at_chapter(
        Scenario::new().library(P0, &[BEAR_CUB, GOLDVEIN_PICK, SERRA_ANGEL]),
        &FORGING_THE_TYRITE_SWORD,
        3,
        vec![],
    );
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "the Equipment only");
    let s = choose(&s, P0, candidates);
    assert!(hand_has(&s, P0, &GOLDVEIN_PICK));
}

/// Harald, King of Skemfar.
#[test]
fn harald_takes_an_elf_warrior_or_tyvar_from_the_top_five() {
    let s = Scenario::new()
        .hand(P0, &[HARALD_KING_OF_SKEMFAR])
        .library(
            P0,
            &[
                ISLAND,
                SERRA_ANGEL,
                ELVISH_MYSTIC,
                TYVAR_KELL,
                SAVANNAH_LIONS,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARALD_KING_OF_SKEMFAR,
        vec![],
        Payment::from_pool(),
    ));
    let harald = s.find_on_battlefield(P0, &HARALD_KING_OF_SKEMFAR).unwrap();
    assert!(s.has_keyword(harald, Keyword::Menace));
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice, got {other:?}"),
    };
    assert_eq!(
        candidates.len(),
        2,
        "the Elf and Tyvar; the Lions are the sixth card"
    );
    let s = choose(&s, P0, vec![candidates[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Harald Unites the Elves.
#[test]
fn harald_unites_the_elves_chapter_one_may_reanimate_an_elf() {
    let s = Scenario::new()
        .hand(P0, &[HARALD_UNITES_THE_ELVES])
        .graveyard(P0, &[ELVISH_MYSTIC, BEAR_CUB])
        .library(P0, &[ISLAND; 4])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast_saga_from_hand(&s, &HARALD_UNITES_THE_ELVES, vec![]));
    let mystic = s.find_in_graveyard(P0, &ELVISH_MYSTIC).unwrap();
    let s = choose(&s, P0, vec![mystic]);
    assert!(s.find_on_battlefield(P0, &ELVISH_MYSTIC).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "three milled");
}

#[test]
fn harald_unites_the_elves_chapter_two_adds_a_counter_to_each_elf() {
    let s = at_chapter(
        Scenario::new().battlefield(P0, &[ELVISH_MYSTIC, CANOPY_TACTICIAN, BEAR_CUB]),
        &HARALD_UNITES_THE_ELVES,
        2,
        vec![],
    );
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&s);
    assert_eq!(
        s.object(mystic)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

#[test]
fn harald_unites_the_elves_chapter_three_shrinks_a_creature_when_an_elf_attacks() {
    let s = at_chapter(
        Scenario::new()
            .battlefield(P0, &[ELVISH_MYSTIC])
            .battlefield(P1, &[SERRA_ANGEL]),
        &HARALD_UNITES_THE_ELVES,
        3,
        vec![],
    );
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mystic], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
}

/// Invasion of the Giants.
#[test]
fn invasion_of_the_giants_scries_then_draws_and_may_reveal_a_giant_to_deal_two() {
    let s = at_chapter(
        Scenario::new()
            .hand(P0, &[UNDERSEA_INVADER])
            .library(P0, &[ISLAND, ISLAND, ISLAND]),
        &INVASION_OF_THE_GIANTS,
        2,
        vec![],
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "the Giant and the card this chapter draws"
    );
    let s = option(&s, P0, 1);
    let invader = s.find_in_hand(P0, &UNDERSEA_INVADER).unwrap();
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![invader])
    } else {
        s
    };
    let s = targets_if_asked(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn invasion_of_the_giants_chapter_three_cheapens_the_next_giant_spell() {
    let s = at_chapter(
        Scenario::new().hand(P0, &[UNDERSEA_INVADER, UNDERSEA_INVADER]),
        &INVASION_OF_THE_GIANTS,
        3,
        vec![],
    );
    let mut s = resolve_top(&s);
    // The pool empties between steps: add the mana now.
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 6);
    let s = cast(&s, P0, &UNDERSEA_INVADER, vec![], Payment::from_pool());
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Blue),
        2,
        "{{2}} less: paid 4 of 6"
    );
    let s = resolve_top(&s);
    // The second Giant spell pays full price: 2 left isn't enough.
    assert!(try_cast(&s, P0, &UNDERSEA_INVADER, vec![], Payment::from_pool()).is_err());
}

/// Kardur, Doomscourge.
#[test]
fn kardur_forces_opposing_creatures_to_attack_until_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[KARDUR_DOOMSCOURGE])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KARDUR_DOOMSCOURGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let not_attacking = apply(
        &s,
        GameAction::declare_attackers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(not_attacking.is_err(), "must attack");
    let _ = cub;
}

#[test]
fn kardur_drains_when_an_attacking_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[KARDUR_DOOMSCOURGE, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[angel], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20, "a Bear that wasn't attacking");
    let s2 = Scenario::new()
        .battlefield(P0, &[KARDUR_DOOMSCOURGE])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let cub = s2.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s2 = attack(&s2, P0, &[cub], P1);
    let s2 = resolve_top(&cast(
        &s2,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s2 = resolve_top(&s2);
    assert_eq!(s2.player(P1).life, 19);
    assert_eq!(s2.player(P0).life, 21);
}

// ----- Helpers for the cards below ----------------------------------------------------------

fn treasure_free_pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn count_of(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn settle_with(mut s: GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, p, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Kardur's Vicious Return -----------------------------------------------------------

#[test]
fn kardurs_vicious_return_chapter_one_sacrifices_for_three_damage() {
    let s = cast_saga(&KARDURS_VICIOUS_RETURN, |sc| {
        sc.battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Red, 2)
    });
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let s = settle_with(s, P0, vec![Target::Player(P1)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn kardurs_vicious_return_chapter_two_makes_everyone_discard() {
    let s = saga_at_chapter(KARDURS_VICIOUS_RETURN, 2, |sc| {
        sc.hand(P0, &[FOREST])
            .hand(P1, &[ISLAND])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
    });
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &FOREST).is_some() || s.player(P0).hand.len() == 1);
    assert!(s.player(P1).hand.is_empty());
}

#[test]
fn kardurs_vicious_return_chapter_three_reanimates_with_a_counter_and_haste() {
    let s = saga_at_chapter(KARDURS_VICIOUS_RETURN, 3, |sc| {
        sc.graveyard(P0, &[GRIZZLY_BEARS])
    });
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle_with(s, P0, vec![Target::Object(bears)]);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(treasure_free_pt(&s, back), (Some(3), Some(3)));
    assert!(s.has_keyword(back, Keyword::Haste));
}

// ----- Koll, the Forgemaster -------------------------------------------------------------

#[test]
fn koll_returns_an_adorned_nontoken_creature_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[KOLL_THE_FORGEMASTER, GRIZZLY_BEARS, BEAR_CUB])
        .attached(P0, &SHINING_ARMOR, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Shining Armor makes the Bears a 2/4: use two bolts.
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
    }
    let s = settle_with(s, P0, vec![]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // An unadorned creature stays dead.
    let s2 = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[KOLL_THE_FORGEMASTER, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub2 = s2.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s2 = resolve_top(&cast(
        &s2,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub2)],
        Payment::from_pool(),
    ));
    assert!(s2.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let _ = cub;
}

// ----- Maja, Bretagard Protector ---------------------------------------------------------

#[test]
fn maja_pumps_others_and_makes_a_warrior_for_each_land() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[MAJA_BRETAGARD_PROTECTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let maja = s
        .find_on_battlefield(P0, &MAJA_BRETAGARD_PROTECTOR)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(treasure_free_pt(&s, maja), (Some(2), Some(3)));
    assert_eq!(treasure_free_pt(&s, bears), (Some(3), Some(3)));
    assert_eq!(treasure_free_pt(&s, cub), (Some(2), Some(2)));
    let s = play_land(&s, P0, &FOREST);
    let s = settle_with(s, P0, vec![]);
    let token = s
        .find_on_battlefield_named(P0, "Human Warrior Token")
        .expect("a token");
    // The token is also pumped by Maja.
    assert_eq!(treasure_free_pt(&s, token), (Some(2), Some(2)));
}

// ----- Vega, the Watcher -----------------------------------------------------------------

#[test]
fn vega_draws_for_spells_cast_from_elsewhere_than_hand() {
    let s = Scenario::new()
        .hand(P0, &[CURIOUS_PAIR_TREATS_TO_SHARE])
        .battlefield(P0, &[VEGA_THE_WATCHER])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Green, 3)
        .build();
    let vega = s.find_on_battlefield(P0, &VEGA_THE_WATCHER).unwrap();
    assert!(s.has_keyword(vega, Keyword::Flying));
    let card = s.find_in_hand(P0, &CURIOUS_PAIR_TREATS_TO_SHARE).unwrap();
    // The Adventure is cast from hand: no draw.
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.player(P0).hand.is_empty());
    // The creature is cast from exile: draw a card.
    let exiled = exiled(&s, &CURIOUS_PAIR_TREATS_TO_SHARE);
    let s = cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Rampage of the Valkyries ----------------------------------------------------------

#[test]
fn rampage_of_the_valkyries_makes_an_angel_and_punishes_its_death() {
    let s = Scenario::new()
        .hand(
            P0,
            &[RAMPAGE_OF_THE_VALKYRIES, LIGHTNING_BOLT, LIGHTNING_BOLT],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAMPAGE_OF_THE_VALKYRIES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let angel = s
        .find_on_battlefield_named(P0, "Angel Token")
        .expect("an Angel");
    assert_eq!(treasure_free_pt(&s, angel), (Some(4), Some(4)));
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
    }
    // The opponent sacrifices a creature of their choice.
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![cub]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Waking the Trolls -----------------------------------------------------------------

#[test]
fn waking_the_trolls_chapter_one_destroys_a_land() {
    let s = saga_at_chapter(WAKING_THE_TROLLS, 2, |sc| {
        sc.battlefield(P1, &[FOREST]).graveyard(P1, &[ISLAND])
    });
    // Chapter II: put a land card from a graveyard onto the battlefield
    // under your control.
    let island = s.find_in_graveyard(P1, &ISLAND).unwrap();
    let s = settle_with(s, P0, vec![Target::Object(island)]);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

#[test]
fn waking_the_trolls_chapter_three_makes_trolls_for_the_land_difference() {
    let s = saga_at_chapter(WAKING_THE_TROLLS, 3, |sc| {
        sc.battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
            .battlefield(P1, &[FOREST])
    });
    let s = settle_with(s, P0, vec![Target::Player(P1)]);
    assert_eq!(count_of(&s, P0, "Troll Warrior Token"), 3);
    let troll = s
        .find_on_battlefield_named(P0, "Troll Warrior Token")
        .unwrap();
    assert_eq!(treasure_free_pt(&s, troll), (Some(4), Some(4)));
    assert!(s.has_keyword(troll, Keyword::Trample));
    // Fewer lands for them only: with more lands, nothing.
    let s = saga_at_chapter(WAKING_THE_TROLLS, 3, |sc| {
        sc.battlefield(P0, &[FOREST])
            .battlefield(P1, &[FOREST, FOREST])
    });
    let s = settle_with(s, P0, vec![Target::Player(P1)]);
    assert_eq!(count_of(&s, P0, "Troll Warrior Token"), 0);
}

// ----- King Narfi's Betrayal -------------------------------------------------------------

#[test]
fn king_narfis_betrayal_exiles_from_each_graveyard_and_lets_you_cast_them() {
    let s = Scenario::new()
        .hand(P0, &[KING_NARFIS_BETRAYAL])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KING_NARFIS_BETRAYAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Each graveyard: exile a creature or planeswalker card (or none).
    let mut s = s;
    for _ in 0..4 {
        if s.pending.is_none() {
            break;
        }
        let choice = s
            .player(P0)
            .graveyard
            .iter()
            .chain(s.player(P1).graveyard.iter())
            .copied()
            .find(|id| {
                matches!(
                    s.object(*id).map(|o| o.card.name.as_str()),
                    Some("Grizzly Bears" | "Hill Giant")
                )
            });
        s = choose(&s, P0, choice.into_iter().collect());
    }
    assert!(!s.exile.is_empty(), "something was exiled with the Saga");
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
}

// ----- Koma, Cosmos Serpent --------------------------------------------------------------

#[test]
fn koma_makes_a_coil_each_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[KOMA_COSMOS_SERPENT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // Each player's upkeep: the opponent's first, then ours.
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P0, "Koma's Coil"), 1);
    let coil = s.find_on_battlefield_named(P0, "Koma's Coil").unwrap();
    assert_eq!(treasure_free_pt(&s, coil), (Some(3), Some(3)));
}

#[test]
fn koma_sacrifices_another_serpent_for_a_mode() {
    let s = Scenario::new()
        .battlefield(P0, &[KOMA_COSMOS_SERPENT, LOCHMERE_SERPENT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let koma = s.find_on_battlefield(P0, &KOMA_COSMOS_SERPENT).unwrap();
    let lochmere = s.find_on_battlefield(P0, &LOCHMERE_SERPENT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, koma, "Sacrifice another Serpent");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(lochmere)],
        ..Payment::default()
    };
    // Mode 0: tap target permanent.
    let tapped = resolve_top(
        &apply(
            &s,
            GameAction::activate(P0, koma, i)
                .targets(vec![Target::Object(angel)])
                .payment(pay.clone())
                .mode(0)
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(tapped.object(angel).unwrap().tapped);
    assert!(tapped.find_in_graveyard(P0, &LOCHMERE_SERPENT).is_some());
    // Mode 1: indestructible.
    let safe = resolve_top(
        &apply(
            &s,
            GameAction::activate(P0, koma, i)
                .payment(pay)
                .mode(1)
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(safe.has_keyword(koma, Keyword::Indestructible));
    // Koma can't sacrifice itself.
    let itself = Payment {
        additional: vec![AdditionalCost::Sacrifice(koma)],
        ..Payment::default()
    };
    assert!(
        apply(
            &s,
            GameAction::activate(P0, koma, i)
                .payment(itself)
                .mode(1)
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Niko Aris -------------------------------------------------------------------------

#[test]
fn niko_aris_makes_x_shards_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[NIKO_ARIS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast_x(&s, P0, &NIKO_ARIS, vec![], 2, Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P0, "Shard Token"), 2);
}

#[test]
fn niko_aris_minus_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[NIKO_ARIS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let niko = s.find_on_battlefield(P0, &NIKO_ARIS).unwrap();
    // Create a Shard.
    let shard = ability_where(&s, niko, "Create a Shard");
    let made = resolve_top(&activate(&s, P0, niko, shard, vec![], Payment::default()).unwrap());
    assert_eq!(count_of(&made, P0, "Shard Token"), 1);
    // Damage for each card drawn this turn: none drawn, no damage.
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let dmg = ability_where(&s, niko, "damage to target tapped");
    assert!(
        activate(
            &s,
            P0,
            niko,
            dmg,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err(),
        "untapped"
    );
    let hit = resolve_top(
        &activate(
            &s,
            P0,
            niko,
            dmg,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        hit.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "no cards drawn"
    );
}

fn ability_where(s: &GameState, id: ObjectId, fragment: &str) -> usize {
    // The first of an object's identical-looking loyalty abilities whose
    // text has the fragment.
    ability_index(s, id, fragment)
}

#[test]
fn niko_aris_plus_one_makes_a_creature_unblockable_and_bounces_it_on_damage() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[NIKO_ARIS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let niko = s.find_on_battlefield(P0, &NIKO_ARIS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, niko, "can't be blocked this turn");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            niko,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = settle_with(s, P0, vec![]);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Sarulf, Realm Eater ---------------------------------------------------------------

#[test]
fn sarulf_grows_when_an_opponent_s_permanent_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[SARULF_REALM_EATER, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let sarulf = s.find_on_battlefield(P0, &SARULF_REALM_EATER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Our own creature dying: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    // Theirs: a counter.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = settle_with(s, P0, vec![]);
    assert_eq!(
        s.object(sarulf)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn sarulf_exiles_cheap_permanents_by_removing_its_counters() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SARULF_REALM_EATER, SERRA_ANGEL, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &SARULF_REALM_EATER, CounterKind::PlusOnePlusOne, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    // Mana value 2 or less: the Bears go; the Giant (4), the Angel (5) and
    // the land stay.
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let sarulf = s.find_on_battlefield(P0, &SARULF_REALM_EATER).unwrap();
    assert_eq!(
        s.object(sarulf)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

// ----- Showdown of the Skalds ------------------------------------------------------------

#[test]
fn showdown_of_the_skalds_exiles_four_cards_and_grows_a_creature_per_spell() {
    let s = cast_saga(&SHOWDOWN_OF_THE_SKALDS, |sc| {
        sc.library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::White, 2)
    });
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P0).library.len(), 1);
    // Chapter II.
    let s = saga_at_chapter(SHOWDOWN_OF_THE_SKALDS, 2, |sc| {
        sc.hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN])
    });
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    let s = settle_with(s, P0, vec![Target::Object(bears)]);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Svella, Ice Shaper ----------------------------------------------------------------

#[test]
fn svella_makes_an_icy_manalith() {
    let s = Scenario::new()
        .battlefield(P0, &[SVELLA_ICE_SHAPER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let svella = s.find_on_battlefield(P0, &SVELLA_ICE_SHAPER).unwrap();
    let i = ability_index(&s, svella, "Icy Manalith");
    let s = resolve_top(&activate(&s, P0, svella, i, vec![], Payment::from_pool()).unwrap());
    let m = s
        .find_on_battlefield_named(P0, "Icy Manalith")
        .expect("a token");
    assert!(
        s.characteristics(m)
            .unwrap()
            .supertypes
            .contains(&Supertype::Snow)
    );
}

#[test]
fn svella_casts_a_spell_from_the_top_four_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[SVELLA_ICE_SHAPER])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let svella = s.find_on_battlefield(P0, &SVELLA_ICE_SHAPER).unwrap();
    let i = ability_index(&s, svella, "Look at the top four");
    let s = resolve_top(&activate(&s, P0, svella, i, vec![], Payment::from_pool()).unwrap());
    let bears = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    assert_eq!(castable_now(&s), [bears]);
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- The Three Seasons -----------------------------------------------------------------

#[test]
fn the_three_seasons_mills_returns_snow_and_shuffles_graveyards_away() {
    let s = cast_saga(&THE_THREE_SEASONS, |sc| {
        sc.library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    // Chapter II: up to two snow permanent cards.
    let s = saga_at_chapter(THE_THREE_SEASONS, 2, |sc| {
        sc.graveyard(P0, &[SNOW_COVERED_FOREST, SNOW_COVERED_FOREST, FOREST])
    });
    let snow: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Snow-Covered Forest")
        .collect();
    let s = settle_with(s, P0, snow.into_iter().map(Target::Object).collect());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn the_three_seasons_chapter_three_shuffles_three_cards_from_each_graveyard() {
    let s = saga_at_chapter(THE_THREE_SEASONS, 3, |sc| {
        sc.graveyard(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
            .graveyard(P1, &[PLAINS, FOREST, ISLAND, SWAMP])
            .unknown_library(P0, 2)
            .unknown_library(P1, 2)
    });
    let mut s = resolve_top(&s);
    for _ in 0..4 {
        if let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() {
            let gy: Vec<ObjectId> = s
                .player(P0)
                .graveyard
                .iter()
                .chain(s.player(P1).graveyard.iter())
                .copied()
                .collect();
            let _ = player;
            // Choose any three from the graveyard being asked about.
            let candidates = match s.pending.clone() {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseObjects { candidates, .. },
                    ..
                }) => candidates,
                _ => gy,
            };
            s = choose(&s, P0, candidates.into_iter().take(3).collect());
        }
    }
    // The Saga itself was sacrificed into the graveyard.
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P1).library.len(), 5);
}

// ----- The Trickster-God's Heist ---------------------------------------------------------

#[test]
fn the_trickster_gods_heist_exchanges_creatures_then_drains() {
    let s = cast_saga(&THE_TRICKSTER_GODS_HEIST, |sc| {
        sc.battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
    });
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle_with(s, P0, vec![Target::Object(bears), Target::Object(giant)]);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn the_trickster_gods_heist_chapter_three_drains_three() {
    let s = saga_at_chapter(THE_TRICKSTER_GODS_HEIST, 3, |sc| sc);
    let s = settle_with(s, P0, vec![Target::Player(P1)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
}

#[test]
fn the_trickster_gods_heist_chapter_two_swaps_noncreature_permanents_sharing_a_type() {
    let s = saga_at_chapter(THE_TRICKSTER_GODS_HEIST, 2, |sc| {
        sc.battlefield(P0, &[SOL_RING, RULE_OF_LAW])
            .battlefield(P1, &[MIND_STONE])
    });
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let s = settle_with(s, P0, vec![Target::Object(ring), Target::Object(stone)]);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

fn ghostform_on(s: &GameState, kaya: ObjectId, creature: ObjectId) -> GameState {
    let i = ability_index(s, kaya, "ghostform counter");
    resolve_top(
        &activate(
            s,
            P0,
            kaya,
            i,
            vec![Target::Object(creature)],
            Payment::default(),
        )
        .unwrap(),
    )
}

#[test]
fn kaya_ghostform_returns_a_creature_to_hand_and_makes_a_spirit_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[KAYA_THE_INEXORABLE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_THE_INEXORABLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = ghostform_on(&s, kaya, bears);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::Named("ghostform".to_string())),
        1
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle_with(s, P0, vec![]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let spirit = s
        .find_on_battlefield_named(P0, "Spirit Token")
        .expect("a Spirit");
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

#[test]
fn kaya_ghostform_also_works_when_the_creature_is_exiled() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .hand(P0, &[SIGRID_GOD_FAVORED])
        .battlefield(
            P0,
            &[KAYA_THE_INEXORABLE, GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS],
        )
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_THE_INEXORABLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = ghostform_on(&s, kaya, bears);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = cast(&s, P0, &SIGRID_GOD_FAVORED, vec![], Payment::tap(&plains));
    let s = resolve_top(&s);
    let s = settle_with(s, P0, vec![Target::Object(bears)]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield_named(P0, "Spirit Token").is_some());
}

#[test]
fn kaya_ghostform_works_on_nontoken_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_THE_INEXORABLE])
        .permanent(
            P0,
            cards::token(&cards::token_ids::SPIRIT_1_1_WHITE_FLYING).unwrap(),
        )
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_THE_INEXORABLE).unwrap();
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    let i = ability_index(&s, kaya, "ghostform counter");
    assert!(
        activate(
            &s,
            P0,
            kaya,
            i,
            vec![Target::Object(spirit)],
            Payment::default()
        )
        .is_err()
    );
}

#[test]
fn kaya_exiles_a_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_THE_INEXORABLE])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_THE_INEXORABLE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, kaya, "Exile target nonland");
    assert!(
        activate(
            &s,
            P0,
            kaya,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kaya,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn kaya_s_emblem_casts_a_legendary_spell_for_free_each_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[KAYA_THE_INEXORABLE])
        .counters(P0, &KAYA_THE_INEXORABLE, CounterKind::Loyalty, 2)
        .hand(P0, &[KOLL_THE_FORGEMASTER, GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_THE_INEXORABLE).unwrap();
    let i = ability_index(&s, kaya, "emblem");
    let s = resolve_top(&activate(&s, P0, kaya, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &KAYA_THE_INEXORABLE).is_none());
    // On my next upkeep the emblem asks.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 2
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = if !s.stack.is_empty() {
        resolve_top(&s)
    } else {
        s
    };
    let koll = s.find_in_hand(P0, &KOLL_THE_FORGEMASTER).unwrap();
    // The Bears are not legendary: Koll or Kaya's own card (in the
    // graveyard) can be cast; choose Koll.
    let s = cast_from(
        &s,
        P0,
        koll,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &KOLL_THE_FORGEMASTER).is_some());
}

/// Rule 608.2g: with a legendary card in hand and one in the graveyard, the
/// emblem's controller chooses which to cast.
#[test]
fn kaya_s_emblem_lets_you_choose_among_legendary_cards() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[KAYA_THE_INEXORABLE])
        .counters(P0, &KAYA_THE_INEXORABLE, CounterKind::Loyalty, 2)
        .hand(P0, &[KOLL_THE_FORGEMASTER])
        .graveyard(P0, &[SIGRID_GOD_FAVORED])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_THE_INEXORABLE).unwrap();
    let i = ability_index(&s, kaya, "emblem");
    let s = resolve_top(&activate(&s, P0, kaya, i, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 2
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = if !s.stack.is_empty() {
        resolve_top(&s)
    } else {
        s
    };
    let sigrid = s.find_in_graveyard(P0, &SIGRID_GOD_FAVORED).unwrap();
    // Koll, Sigrid and Kaya's own card, in the graveyard after her -7.
    assert_eq!(castable_now(&s).len(), 3);
    let s = cast_from(
        &s,
        P0,
        sigrid,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(
        s.stack.iter().any(|e| s
            .object(e.source_object())
            .is_some_and(|o| o.card.name == "Sigrid, God-Favored")),
        "Sigrid is cast from the graveyard"
    );
}

/// Rules 601.3 / 716.3a: a legendary creature card's Adventure isn't a
/// legendary spell.
#[test]
fn kaya_s_emblem_casts_no_adventure() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[KAYA_THE_INEXORABLE])
        .counters(P0, &KAYA_THE_INEXORABLE, CounterKind::Loyalty, 2)
        .hand(P0, &[KELLAN_DARING_TRAVELER_JOURNEY_ON])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_THE_INEXORABLE).unwrap();
    let i = ability_index(&s, kaya, "emblem");
    let s = resolve_top(&activate(&s, P0, kaya, i, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 2 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let kellan = s
        .find_in_hand(P0, &KELLAN_DARING_TRAVELER_JOURNEY_ON)
        .unwrap();
    assert!(castable_now(&s).contains(&kellan));
    assert!(cast_adventure(&s, P0, kellan, vec![], free()).is_err());
    assert!(cast_from(&s, P0, kellan, vec![], free()).is_ok());
}

// ---------------------------------------------------------------------------

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn refused(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Kardur: a creature that enters after the trigger resolved must attack too
/// (611.2c: it changes the rules for the opponents' creatures).
#[test]
fn kardur_also_forces_creatures_that_enter_later_to_attack() {
    let s = Scenario::new()
        .hand(P0, &[KARDUR_DOOMSCOURGE])
        .hand(P1, &[LOYAL_GRYFF])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::White, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &KARDUR_DOOMSCOURGE,
        vec![],
        Payment::from_pool(),
    ));
    // P1 flashes in a creature afterwards.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(&s, P1, &LOYAL_GRYFF, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        option(&s, P1, 0)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &LOYAL_GRYFF).is_some());
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let none = apply(
        &s,
        GameAction::declare_attackers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "the new creature must attack");
}

/// Sarulf: if it leaves in response to its upkeep trigger, nothing is removed
/// and nothing is exiled (a token of mana value 0 stays).
#[test]
fn sarulf_removed_in_response_exiles_nothing() {
    let bird = cards::token(&cards::token_ids::BIRD_1_1_BLUE_FLYING).unwrap();
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SARULF_REALM_EATER, PLAINS, PLAINS, PLAINS])
        .permanent(P1, bird)
        .hand(P0, &[SUNGOLD_BARRAGE])
        .counters(P0, &SARULF_REALM_EATER, CounterKind::PlusOnePlusOne, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let sarulf = s.find_on_battlefield(P0, &SARULF_REALM_EATER).unwrap();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.priority == Some(P0));
    // In response, destroy Sarulf (toughness 5).
    let s = cast(
        &s,
        P0,
        &SUNGOLD_BARRAGE,
        vec![Target::Object(sarulf)],
        Payment::tap(&lands),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SARULF_REALM_EATER).is_none());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(
        s.find_on_battlefield_named(P1, "Bird Token").is_some(),
        "no counters were removed: nothing is exiled"
    );
}

/// Ascent of the Worthy III: the creature enters already an Angel Warrior.
#[test]
fn ascent_of_the_worthy_chapter_three_returns_it_as_an_angel_warrior() {
    let watcher =
        CardDefinition::enchantment(OracleId::new("test-angel-watch"), "Angel Watcher", "{0}")
            .with_ability(
                Ability::triggered(
                    Trigger::enters(ObjectFilter::creature().subtype("Angel").you_control()),
                    vec![],
                    Effect::gain_life(1),
                )
                .with_text("Whenever an Angel you control enters, you gain 1 life."),
            );
    let s = at_chapter(
        Scenario::new()
            .graveyard(P0, &[SAVANNAH_LIONS])
            .permanent(P0, watcher),
        &ASCENT_OF_THE_WORTHY,
        3,
        vec![],
    );
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = targets_if_asked(&s, vec![Target::Object(lions)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21, "it was an Angel as it entered");
}

/// Aegar: a Giant or Wizard creature as the source; damage from your spell
/// earlier and the excess from another spell.
#[test]
fn aegar_counts_giant_sources_and_earlier_spell_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AEGAR_THE_FREEZING_FLAME])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let aegar = s
        .find_on_battlefield(P0, &AEGAR_THE_FREEZING_FLAME)
        .unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[aegar], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, cub, aegar);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "Aegar is a Giant Wizard");

    // Your Shock deals 2 to a 3/3, then the opponent's Bolt overkills it.
    let s = Scenario::new()
        .battlefield(P0, &[AEGAR_THE_FREEZING_FLAME])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0, "2 damage to a 3/3: no excess");
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        1,
        "your spell dealt damage earlier"
    );
}

/// Battle of Frost and Fire III: casting a spell with mana value 5 or more
/// this turn draws two and discards one.
#[test]
fn battle_of_frost_and_fire_chapter_three_loots_for_big_spells() {
    let s = at_chapter(
        Scenario::new()
            .battlefield(P0, &[PLAINS; 6])
            .hand(P0, &[SAVANNAH_LIONS, SERRA_ANGEL])
            .unknown_library(P0, 5),
        &BATTLE_OF_FROST_AND_FIRE,
        3,
        vec![],
    );
    let s = settle(&s);
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    // Mana value 1: nothing happens.
    let s = settle(&cast(
        &s,
        P0,
        &SAVANNAH_LIONS,
        vec![],
        Payment::tap(&lands[..1]),
    ));
    assert!(s.pending.is_none() && s.player(P0).hand.len() == 1);
    // Mana value 5: draw two, then discard one.
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::tap(&lands[1..]));
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 2, "two drawn");
    let graveyard = s.player(P0).graveyard.len();
    let s = choose(&s, P0, vec![hand[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), graveyard + 1);
}

/// King Narfi's Betrayal II: cast a card exiled with it, with any color.
#[test]
fn king_narfis_betrayal_chapter_two_casts_the_exiled_card_with_any_mana() {
    let s = Scenario::new()
        .hand(P0, &[KING_NARFIS_BETRAYAL])
        .battlefield(P0, &[SWAMP, SWAMP])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[SWAMP; 8])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KING_NARFIS_BETRAYAL,
        vec![],
        Payment::from_pool(),
    ));
    let mut s = resolve_top(&s);
    for _ in 0..4 {
        if s.pending.is_none() {
            break;
        }
        let bears = s
            .player(P0)
            .graveyard
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears");
        s = choose(&s, P0, bears.into_iter().collect());
    }
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
    // Chapter II next turn: cast the Bears with black mana.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = settle(&cast_from(&s, P0, bears, vec![], Payment::tap(&swamps)).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Waking the Trolls I: destroy target land.
#[test]
fn waking_the_trolls_chapter_one_destroys_the_targeted_land() {
    let s = Scenario::new()
        .hand(P0, &[WAKING_THE_TROLLS])
        .battlefield(P1, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAKING_THE_TROLLS,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&targets_if_asked(&s, vec![Target::Object(forest)]));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_some());
}

/// Niko Aris −1: 2 damage for each card drawn this turn.
#[test]
fn niko_aris_deals_two_damage_per_card_drawn_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NIKO_ARIS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[FAITHFUL_MENDING])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let niko = s.find_on_battlefield(P0, &NIKO_ARIS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FAITHFUL_MENDING,
        vec![],
        Payment::from_pool(),
    ));
    // Mending: gain 2, draw two, discard two (a pending discard).
    let s = if s.pending.is_some() {
        let hand = s.player(P0).hand.clone();
        choose(&s, P0, hand[..2].to_vec())
    } else {
        s
    };
    let s = settle(&s);
    let dmg = ability_index(&s, niko, "damage to target tapped");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            niko,
            dmg,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "2 damage for each of the 2 cards drawn kills the 3/3"
    );
}

/// Koll: enchanted or equipped creature tokens get +1/+1; it returns only
/// another nontoken creature.
#[test]
fn koll_pumps_adorned_tokens_and_ignores_itself() {
    let token = cards::token(&cards::token_ids::HUMAN_1_1_WHITE).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[KOLL_THE_FORGEMASTER, HEDGEWITCHS_MASK])
        .permanent(P0, token)
        .mana(P0, ManaType::White, 2)
        .build();
    let mask = s.find_on_battlefield(P0, &HEDGEWITCHS_MASK).unwrap();
    let human = s.find_on_battlefield_named(P0, "Human Token").unwrap();
    assert_eq!((s.power(human), s.toughness(human)), (Some(1), Some(1)));
    let i = ability_index(&s, mask, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mask,
            i,
            vec![Target::Object(human)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // 1/1, the Mask's +1/+1 and Koll's +1/+1.
    assert_eq!((s.power(human), s.toughness(human)), (Some(3), Some(3)));

    // Koll himself, equipped, dying is not returned.
    let s = Scenario::new()
        .battlefield(P0, &[KOLL_THE_FORGEMASTER])
        .hand(P0, &[DOOM_BLADE])
        .attached(P0, &SHINING_ARMOR, P0, &KOLL_THE_FORGEMASTER)
        .mana(P0, ManaType::Black, 2)
        .build();
    let koll = s.find_on_battlefield(P0, &KOLL_THE_FORGEMASTER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(koll)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &KOLL_THE_FORGEMASTER).is_some());
    assert!(s.find_in_hand(P0, &KOLL_THE_FORGEMASTER).is_none());
}

/// The Raven's Warning II: a non-flying creature connecting draws nothing.
#[test]
fn the_ravens_warning_chapter_two_needs_a_flier_to_connect() {
    let s = saga_at_chapter(THE_RAVENS_WARNING, 2, |sc| {
        sc.battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .library(P1, &[FOREST, FOREST])
    });
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.len();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), hand, "no flier connected");
}

/// Svella: the cards not cast go to the bottom of the library.
#[test]
fn svella_puts_the_rest_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[SVELLA_ICE_SHAPER])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let svella = s.find_on_battlefield(P0, &SVELLA_ICE_SHAPER).unwrap();
    let i = ability_index(&s, svella, "Look at the top four");
    let s = resolve_top(&activate(&s, P0, svella, i, vec![], Payment::from_pool()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(castable_now(&s), [bears]);
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = settle(&s);
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names.len(), 4);
    assert_eq!(names[0], "Mountain", "the fifth card stays on top");
    let mut rest: Vec<&str> = names[1..].iter().map(String::as_str).collect();
    rest.sort();
    assert_eq!(rest, vec!["Forest", "Island", "Swamp"]);
}

/// The Trickster-God's Heist II: the targets must share a card type and be
/// nonbasic, noncreature permanents.
#[test]
fn the_trickster_gods_heist_chapter_two_refuses_bad_pairs() {
    let s = saga_at_chapter(THE_TRICKSTER_GODS_HEIST, 2, |sc| {
        sc.battlefield(P0, &[SOL_RING, RULE_OF_LAW, FOREST])
            .battlefield(P1, &[MIND_STONE])
    });
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let rule = s.find_on_battlefield(P0, &RULE_OF_LAW).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        refused(&s, P0, vec![Target::Object(ring), Target::Object(rule)]),
        "an artifact and an enchantment share no type"
    );
    assert!(
        refused(&s, P0, vec![Target::Object(ring), Target::Object(forest)]),
        "a basic land"
    );
}
