//! Behaviour tests for the multicolored Outlaws of Thunder Junction Commander
//! (OTC) cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

/// `s` (P0's main phase) with these attackers of P0's having hit P1
/// unblocked: the combat damage step, its triggers on the stack.
fn hit_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(&to_declare_attackers(s), P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

fn postcombat(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::PostcombatMain && (s.priority.is_some() || s.pending.is_some())
    })
}

/// Eris costs {2} less for each different mana value: Shock and Lightning
/// Bolt (1), Divination (3) and the split card Fire // Ice (4, both halves:
/// the ruling) are three; Fireball's {X} is 0 (the ruling), so it's 1 too. A
/// creature card and an opponent's cards don't count.
#[test]
fn eris_costs_less_for_different_mana_values() {
    let cast_with = |cards: &[OracleId], generic: u32| {
        let s = Scenario::new()
            .hand(P0, &[ERIS_ROAR_OF_THE_STORM])
            .graveyard(P0, cards)
            .graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[COUNTERSPELL])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        try_cast(
            &s,
            P0,
            &ERIS_ROAR_OF_THE_STORM,
            vec![],
            Payment::from_pool(),
        )
    };
    let three = [SHOCK, LIGHTNING_BOLT, FIREBALL, DIVINATION, FIRE_ICE];
    assert!(cast_with(&three, 1).is_err());
    assert!(cast_with(&three, 2).is_ok());
    assert!(cast_with(&[], 7).is_err());
    assert!(cast_with(&[], 8).is_ok());
}

/// "Whenever you cast your second spell each turn": Eris being the first, the
/// next spell is the second (the ruling), and the third does nothing.
#[test]
fn eris_makes_a_dragon_elemental_for_your_second_spell() {
    let s = Scenario::new()
        .hand(P0, &[ERIS_ROAR_OF_THE_STORM, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 8)
        .mana(P0, ManaType::Red, 3)
        .build();
    let face = || vec![Target::Player(P1)];
    let s = play(&s, P0, &ERIS_ROAR_OF_THE_STORM, vec![]);
    let eris = bf(&s, P0, &ERIS_ROAR_OF_THE_STORM);
    assert!(s.has_keyword(eris, Keyword::Flying));
    let s = cast(&s, P0, &SHOCK, face(), Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "the Shock, prowess and the Dragon");
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, eris), (5, 5));
    let token = bf(&s, P0, &token_ids::DRAGON_ELEMENTAL);
    assert_eq!(pt(&s, token), (4, 4));
    assert!(s.has_keyword(token, Keyword::Flying));
    let s = resolve_stack(&cast(&s, P0, &SHOCK, face(), Payment::from_pool()));
    assert_eq!(pt(&s, token), (5, 5), "prowess");
    assert_eq!(
        s.find_all_on_battlefield(P0, &token_ids::DRAGON_ELEMENTAL)
            .len(),
        1
    );
}

/// Felix: a creature's own "deals combat damage to a player" ability, an
/// Equipment's, and a "one or more" ability each trigger an additional time.
#[test]
fn felix_doubles_combat_damage_triggers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                FELIX_FIVE_BOOTS,
                SCROLL_THIEF,
                GRIZZLY_BEARS,
                PROFESSIONAL_FACE_BREAKER,
            ],
        )
        .attached(P0, &ROGUES_GLOVES, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .build();
    let thief = bf(&s, P0, &SCROLL_THIEF);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // Scroll Thief's and the Gloves' twice each, and the Face-Breaker's once
    // for both creatures, twice.
    let s = hit_with(&s, &[thief, bears]);
    assert_eq!(s.stack.len(), 6);
}

/// Two Felixes: three times (the ruling). An opponent's permanent, a trigger
/// on another result of the damage (lifelink's life gain, Ajani's Pridemate:
/// the ruling), and noncombat causes aren't doubled.
#[test]
fn felix_counts_each_felix_and_only_combat_damage() {
    let mut second = Scenario::new()
        .battlefield(P0, &[FELIX_FIVE_BOOTS, SCROLL_THIEF])
        .permanent(
            P0,
            CardDefinition::creature(OracleId::new("test-felix"), "Felix Again", "{1}", &[], 1, 1)
                .with_ability(
                    cards::card(&FELIX_FIVE_BOOTS)
                        .unwrap()
                        .abilities
                        .last()
                        .unwrap()
                        .clone(),
                ),
        )
        .unknown_library(P0, 5)
        .build();
    let thief = bf(&second, P0, &SCROLL_THIEF);
    second = hit_with(&second, &[thief]);
    assert_eq!(second.stack.len(), 3);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[FELIX_FIVE_BOOTS, AJANIS_PRIDEMATE, OLIVIA_OPULENT_OUTLAW],
        )
        .build();
    let olivia = bf(&s, P0, &OLIVIA_OPULENT_OUTLAW);
    let s = hit_with(&s, &[olivia]);
    // The Treasure trigger twice, the Pridemate's once.
    assert_eq!(s.stack.len(), 3);
}

/// Damage from an opponent's creature isn't "a creature you control" dealing
/// it, whoever's trigger it is.
#[test]
fn felix_ignores_opponents_creatures() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[FELIX_FIVE_BOOTS])
        .battlefield(P1, &[SCROLL_THIEF])
        .unknown_library(P1, 5)
        .build();
    let thief = bf(&s, P1, &SCROLL_THIEF);
    let s = attack(&to_declare_attackers(&s), P1, &[thief], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
}

/// Felix's menace and ward {2}.
#[test]
fn felix_has_menace_and_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FELIX_FIVE_BOOTS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let felix = bf(&s, P0, &FELIX_FIVE_BOOTS);
    assert!(s.has_keyword(felix, Keyword::Menace));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(felix)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    assert!(s.stack.is_empty(), "countered");
}

/// Gonti: one card however many creatures connect, which only you may look at
/// and play, with mana of any type, for {1} less.
#[test]
fn gonti_takes_a_card_and_casts_it_for_less() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GONTI_CANNY_ACQUISITOR,
                GRIZZLY_BEARS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[HILL_GIANT])
        .library(P1, &[HILL_GIANT, FOREST, FOREST])
        .build();
    let gonti = bf(&s, P0, &GONTI_CANNY_ACQUISITOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = hit_with(&s, &[gonti, bears]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let card = exiled(&s, &HILL_GIANT);
    assert_eq!(s.exile.len(), 1);
    assert!(s.object(card).unwrap().face_down);
    assert!(s.visible_to(card, P0) && !s.visible_to(card, P1));
    let s = postcombat(&s);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    // A card of your own costs what it costs, in its colors.
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::tap(&plains)).is_err());
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&plains[..2])).is_err());
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&plains)).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Gonti's exiled land is played as your land for the turn, even once Gonti
/// is gone (the ruling).
#[test]
fn gonti_plays_an_exiled_land_after_leaving() {
    let s = Scenario::new()
        .battlefield(P0, &[GONTI_CANNY_ACQUISITOR])
        .hand(P0, &[MURDER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .library(P1, &[MOUNTAIN, FOREST])
        .build();
    let gonti = bf(&s, P0, &GONTI_CANNY_ACQUISITOR);
    let s = postcombat(&resolve_top(&hit_with(&s, &[gonti])));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(gonti)],
        Payment::tap(&swamps),
    ));
    assert!(s.find_in_graveyard(P0, &GONTI_CANNY_ACQUISITOR).is_some());
    let card = exiled(&s, &MOUNTAIN);
    assert!(s.visible_to(card, P0));
    let s = act(&s, GameAction::play_land(P0, card).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Olivia: one Treasure for all the outlaws that connect together, none for a
/// creature that isn't one.
#[test]
fn olivia_makes_a_treasure_when_outlaws_connect() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[OLIVIA_OPULENT_OUTLAW, HELLSPUR_POSSE_BOSS, GRIZZLY_BEARS],
        )
        .build();
    let olivia = bf(&s, P0, &OLIVIA_OPULENT_OUTLAW);
    let boss = bf(&s, P0, &HELLSPUR_POSSE_BOSS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(hit_with(&s, &[bears]).stack.is_empty());
    let s = hit_with(&s, &[olivia, boss]);
    assert_eq!(s.player(P0).life, 23, "lifelink");
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &token_ids::TREASURE).len(), 1);
}

/// "{3}, Sacrifice two Treasures: Put two +1/+1 counters on each creature you
/// control. Activate only as a sorcery."
#[test]
fn olivia_sacrifices_two_treasures_for_counters() {
    let at = |step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[OLIVIA_OPULENT_OUTLAW, GRIZZLY_BEARS, SOL_RING])
            .battlefield(P1, &[HILL_GIANT])
            .permanent(P0, cards::token(&token_ids::TREASURE).unwrap())
            .permanent(P0, cards::token(&token_ids::TREASURE).unwrap())
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let activate_with = |s: &GameState, sacrificed: &[ObjectId]| {
        let olivia = bf(s, P0, &OLIVIA_OPULENT_OUTLAW);
        let i = ability_index(s, olivia, "Sacrifice two Treasures");
        let payment = Payment {
            additional: sacrificed
                .iter()
                .map(|id| AdditionalCost::Sacrifice(*id))
                .collect(),
            ..Payment::from_pool()
        };
        activate(s, P0, olivia, i, vec![], payment)
    };
    let s = at(Step::PrecombatMain);
    let treasures = s.find_all_on_battlefield(P0, &token_ids::TREASURE);
    let ring = bf(&s, P0, &SOL_RING);
    assert!(activate_with(&s, &treasures[..1]).is_err());
    assert!(activate_with(&s, &[treasures[0], treasures[0]]).is_err());
    assert!(activate_with(&s, &[treasures[0], ring]).is_err());
    let s = resolve_top(&activate_with(&s, &treasures).unwrap());
    assert!(s.find_on_battlefield(P0, &token_ids::TREASURE).is_none());
    assert_eq!(pt(&s, bf(&s, P0, &OLIVIA_OPULENT_OUTLAW)), (5, 5));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    let s = at(Step::End);
    let treasures = s.find_all_on_battlefield(P0, &token_ids::TREASURE);
    assert!(activate_with(&s, &treasures).is_err(), "sorcery speed");
}

/// Stella Lee: your second spell each turn exiles your top card, playable
/// until the end of your next turn.
#[test]
fn stella_lee_exiles_a_card_to_play_until_your_next_turn_ends() {
    let s = Scenario::new()
        .battlefield(P0, &[STELLA_LEE_WILD_CARD, MOUNTAIN])
        .hand(P0, &[SHOCK, SHOCK])
        .library(P0, &[LIGHTNING_BOLT, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let face = || vec![Target::Player(P1)];
    let s = play(&s, P0, &SHOCK, face());
    assert!(s.exile.is_empty());
    let s = resolve_stack(&cast(&s, P0, &SHOCK, face(), Payment::from_pool()));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let next = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let next = advance_until(&next, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let mountain = Payment::tap(&[bf(&next, P0, &MOUNTAIN)]);
    let cast = cast_from(&next, P0, bolt, face(), mountain.clone()).unwrap();
    assert_eq!(resolve_top(&cast).player(P1).life, 13);
    let after = advance_until(&next, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    assert!(cast_from(&after, P0, bolt, face(), mountain).is_err());
}

/// "{T}: Copy target instant or sorcery spell you control. ... Activate only
/// if you've cast three or more spells this turn."
#[test]
fn stella_lee_copies_your_third_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[STELLA_LEE_WILD_CARD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT, MEMNITE],
        )
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let face = || vec![Target::Player(P1)];
    let bolt = |s: &GameState| cast(s, P0, &LIGHTNING_BOLT, face(), Payment::from_pool());
    let copy = |s: &GameState, spell: ObjectId| {
        use_ability(
            s,
            P0,
            &STELLA_LEE_WILD_CARD,
            "Copy target",
            vec![Target::Object(spell)],
        )
    };
    let s = resolve_stack(&bolt(&s));
    let two = bolt(&s);
    let spell = spell_at(&two, 0);
    assert!(copy(&two, spell).is_err(), "two spells");
    let s = bolt(&resolve_stack(&two));
    let spell = spell_at(&s, 0);
    let s = resolve_top(&copy(&s, spell).unwrap());
    // New targets may be chosen; the copy isn't cast.
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(s.pending.is_some());
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 11);
}

/// Stella Lee can't copy a creature spell or an opponent's.
#[test]
fn stella_lee_copies_only_your_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[STELLA_LEE_WILD_CARD])
        .hand(P0, &[SHOCK, SHOCK, MEMNITE])
        .hand(P1, &[SHOCK])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let face = |p| vec![Target::Player(p)];
    let s = resolve_stack(&cast(&s, P0, &SHOCK, face(P1), Payment::from_pool()));
    let s = resolve_stack(&cast(&s, P0, &SHOCK, face(P1), Payment::from_pool()));
    let s = cast(&s, P0, &MEMNITE, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &SHOCK, face(P0), Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    for i in 0..2 {
        let target = vec![Target::Object(spell_at(&s, i))];
        assert!(use_ability(&s, P0, &STELLA_LEE_WILD_CARD, "Copy target", target).is_err());
    }
}

/// Vihaan at the beginning of combat, each player with a Treasure: the
/// trigger resolved, `accept` answered.
fn vihaan_at_combat(accept: bool) -> GameState {
    let treasure = || cards::token(&token_ids::TREASURE).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[VIHAAN_GOLDWAKER, SOL_RING, HELLSPUR_POSSE_BOSS])
        .permanent(P0, treasure())
        .permanent(P1, treasure())
        .unknown_library(P1, 2)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    option(&s, P0, accept as usize)
}

/// Vihaan: "Other outlaws you control have vigilance and haste", and
/// Treasures become 3/3 Construct Assassins, outlaws themselves, keeping
/// their mana ability (the ruling) until end of turn.
#[test]
fn vihaan_wakes_your_treasures() {
    let s = vihaan_at_combat(true);
    let vihaan = bf(&s, P0, &VIHAAN_GOLDWAKER);
    let boss = bf(&s, P0, &HELLSPUR_POSSE_BOSS);
    let treasure = bf(&s, P0, &token_ids::TREASURE);
    for k in [Keyword::Vigilance, Keyword::Haste] {
        assert!(s.has_keyword(boss, k));
        assert!(s.has_keyword(treasure, k));
    }
    assert!(!s.has_keyword(vihaan, Keyword::Vigilance));
    assert_eq!(pt(&s, treasure), (3, 3));
    let c = s.characteristics(treasure).unwrap();
    for t in ["Treasure", "Construct", "Assassin"] {
        assert!(c.has_subtype(t));
    }
    assert!(c.has_type(CardType::Artifact) && c.is_creature());
    assert!(!s.is_creature(bf(&s, P1, &token_ids::TREASURE)));
    assert!(!s.is_creature(bf(&s, P0, &SOL_RING)));
    let hit = hit_with(&s, &[treasure]);
    assert_eq!(hit.player(P1).life, 17);
    assert!(!hit.object(treasure).unwrap().tapped, "vigilance");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(treasure)],
        ..Payment::default()
    };
    let mana = activate_for_mana(&s, P0, treasure, 0, Payment::default(), ManaType::Blue)
        .or_else(|_| activate_for_mana(&s, P0, treasure, 0, paid, ManaType::Blue))
        .unwrap();
    assert_eq!(mana.player(P0).mana_pool.total(), 1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(treasure));
}

#[test]
fn vihaan_may_leave_the_treasures_alone() {
    let s = vihaan_at_combat(false);
    assert!(!s.is_creature(bf(&s, P0, &token_ids::TREASURE)));
}

/// Yuma costs {1} less for each land card in your graveyard.
#[test]
fn yuma_costs_less_for_lands_in_your_graveyard() {
    let cast_with = |lands: usize, generic: u32| {
        let s = Scenario::new()
            .hand(P0, &[YUMA_PROUD_PROTECTOR])
            .graveyard(P0, &vec![FOREST; lands])
            .graveyard(P1, &[FOREST])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        try_cast(&s, P0, &YUMA_PROUD_PROTECTOR, vec![], Payment::from_pool())
    };
    assert!(cast_with(2, 2).is_err());
    assert!(cast_with(2, 3).is_ok());
    assert!(cast_with(7, 0).is_ok());
}

/// "Whenever Yuma enters or attacks, you may sacrifice a land. If you do, draw
/// a card." A Desert sacrificed makes a Plant Warrior, a Forest doesn't.
#[test]
fn yuma_sacrifices_a_land_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[YUMA_PROUD_PROTECTOR, DESERT, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[SWAMP])
        .unknown_library(P0, 3)
        .build();
    let yuma = bf(&s, P0, &YUMA_PROUD_PROTECTOR);
    let desert = bf(&s, P0, &DESERT);
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[yuma], P1));
    let warriors = |s: &GameState| {
        s.find_all_on_battlefield(P0, &token_ids::PLANT_WARRIOR)
            .len()
    };
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).library.len(), 3);
    assert!(declined.stack.is_empty());
    let drew = resolve_stack(&choose(&s, P0, vec![forest]));
    assert_eq!(drew.player(P0).library.len(), 2);
    assert_eq!(warriors(&drew), 0);
    let s = choose(&s, P0, vec![desert]);
    assert_eq!(s.player(P0).library.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(warriors(&s), 1);
    assert_eq!(pt(&s, bf(&s, P0, &token_ids::PLANT_WARRIOR)), (4, 2));
}

/// Yuma's enters trigger, from casting it.
#[test]
fn yuma_triggers_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[YUMA_PROUD_PROTECTOR])
        .battlefield(P0, &[FOREST])
        .graveyard(P0, &[SWAMP; 5])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&play(&s, P0, &YUMA_PROUD_PROTECTOR, vec![]));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.player(P0).library.is_empty());
}

/// "From anywhere": milled Deserts, one Plant Warrior each; under Dune Chanter
/// every land card of yours is a Desert. An opponent's Desert makes nothing.
#[test]
fn yuma_makes_a_warrior_for_each_desert_put_into_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[YUMA_PROUD_PROTECTOR, DUNE_CHANTER])
        .library(P0, &[DESERT, FOREST])
        .build();
    let s = resolve_stack(&use_ability(&s, P0, &DUNE_CHANTER, "Mill", vec![]).unwrap());
    let warriors = s.find_all_on_battlefield(P0, &token_ids::PLANT_WARRIOR);
    assert_eq!(warriors.len(), 2);
    let s = Scenario::new()
        .battlefield(P0, &[YUMA_PROUD_PROTECTOR, LEYLINE_DOWSER, LEYLINE_DOWSER])
        .library(P0, &[DESERT, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let dowsers = s.find_all_on_battlefield(P0, &LEYLINE_DOWSER);
    let dowse = |s: &GameState, id| {
        let i = ability_index(s, id, "Mill");
        resolve_stack(&activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap())
    };
    let s = dowse(&s, dowsers[0]);
    assert!(
        s.find_on_battlefield(P0, &token_ids::PLANT_WARRIOR)
            .is_some()
    );
    let s = dowse(&s, dowsers[1]);
    assert_eq!(
        s.find_all_on_battlefield(P0, &token_ids::PLANT_WARRIOR)
            .len(),
        1,
        "a Forest isn't a Desert"
    );
}

/// "If it is put into your graveyard at the same time as a Desert card you
/// own, its ability won't trigger" (the ruling); an opponent's Desert never
/// triggers it.
#[test]
fn yuma_must_still_be_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[YUMA_PROUD_PROTECTOR, DESERT])
        .hand(P0, &[JOKULHAUPS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = play(&s, P0, &JOKULHAUPS, vec![]);
    assert!(s.find_in_graveyard(P0, &DESERT).is_some());
    assert!(s.stack.is_empty());

    let s = Scenario::new()
        .battlefield(P0, &[YUMA_PROUD_PROTECTOR])
        .battlefield(P1, &[DESERT])
        .hand(P0, &[STONE_RAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let desert = bf(&s, P1, &DESERT);
    let s = play(&s, P0, &STONE_RAIN, vec![Target::Object(desert)]);
    assert!(s.find_in_graveyard(P1, &DESERT).is_some());
    assert!(s.stack.is_empty());
}

/// Graywater's Fixer: only the outlaw creature cards in your graveyard have
/// encore, for generic mana equal to their mana value, and only while it's
/// on the battlefield.
#[test]
fn graywaters_fixer_gives_outlaws_encore() {
    let encore = |fixer: bool, card: &OracleId, mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &vec![GRAYWATERS_FIXER; usize::from(fixer)])
            .graveyard(
                P0,
                &[
                    DIRE_FLEET_NECKBREAKER,
                    WOODLAND_CHANGELING,
                    GRIZZLY_BEARS,
                    GRAYWATERS_FIXER,
                ],
            )
            .graveyard(P1, &[DIRE_FLEET_NECKBREAKER])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let id = s.find_in_graveyard(P0, card).unwrap();
        let theirs = s.find_in_graveyard(P1, &DIRE_FLEET_NECKBREAKER).unwrap();
        let has = |id| {
            let abilities = s.abilities_of(id);
            abilities
                .iter()
                .position(|a| matches!(a, Ability::Encore(_)))
        };
        assert!(has(theirs).is_none(), "your graveyard");
        let s = activate(&s, P0, id, has(id)?, vec![], Payment::from_pool());
        Some(s.map(|s| resolve_top(&s)))
    };
    for (card, value) in [
        (&DIRE_FLEET_NECKBREAKER, 4),
        (&WOODLAND_CHANGELING, 2),
        (&GRAYWATERS_FIXER, 4),
    ] {
        assert!(encore(true, card, value - 1).unwrap().is_err());
        let s = encore(true, card, value).unwrap().unwrap();
        assert!(s.find_in_graveyard(P0, card).is_none());
        let token = s
            .permanents()
            .find(|o| o.card.is_token && o.card.oracle_id.as_ref() == Some(card))
            .unwrap()
            .id;
        assert!(s.has_keyword(token, Keyword::Haste));
        assert!(encore(false, card, 9).is_none(), "{card}");
    }
    assert!(encore(true, &GRIZZLY_BEARS, 9).is_none(), "not an outlaw");
}

/// Felix and an ability that triggers on the total a creature dealt (Spirit
/// Link: "whenever enchanted creature deals damage"): the creature dealing
/// combat damage to a player caused it (603.2d), so it triggers twice.
#[test]
fn felix_doubles_a_trigger_on_the_damage_a_creature_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[FELIX_FIVE_BOOTS, GRIZZLY_BEARS])
        .attached(P0, &SPIRIT_LINK, P0, &GRIZZLY_BEARS)
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.stack.len(), 2);
}

/// Felix and a "one or more creatures deal combat damage" ability when the
/// first creature dealt it to a planeswalker and the second to the player
/// (603.2c, 603.2d): the second one's damage is a cause too.
#[test]
fn felix_doubles_a_one_or_more_trigger_whichever_damage_comes_first() {
    let s = Scenario::new()
        .battlefield(P0, &[FELIX_FIVE_BOOTS, GRIZZLY_BEARS, HILL_GIANT])
        .permanent(
            P0,
            CardDefinition::artifact(OracleId::new("test-horn"), "Horn", "{1}").with_ability(
                Ability::triggered(
                    Trigger::OneOrMore(
                        EventFilter::new(EventKind::DamageDealt)
                            .source(ObjectFilter::creature().you_control())
                            .with(EventPredicate::Combat(true)),
                    ),
                    vec![],
                    Effect::gain_life(1),
                ),
            ),
        )
        .permanent(P1, test_jace())
        .build();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let [bears, giant] = [&GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
    for (at_jace, at_player) in [(bears, giant), (giant, bears)] {
        let s = act(
            &to_declare_attackers(&s),
            GameAction::declare_attackers(
                P0,
                vec![
                    AttackDeclaration {
                        attacker: at_jace,
                        target: AttackTarget::Planeswalker(jace),
                    },
                    AttackDeclaration {
                        attacker: at_player,
                        target: AttackTarget::Player(P1),
                    },
                ],
            )
            .build(),
        );
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        assert_eq!(s.stack.len(), 2);
    }
}
