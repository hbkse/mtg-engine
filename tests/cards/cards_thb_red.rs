//! Behaviour tests for the red Theros Beyond Death (THB) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn answer_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    settle(&choose_targets(s, P0, targets))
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

fn block_refused(s: &GameState, player: PlayerId, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(player, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn in_exile(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.name == name)
}

fn in_graveyard(s: &GameState, player: PlayerId, name: &str) -> bool {
    s.player(player)
        .graveyard
        .iter()
        .any(|id| s.object(*id).unwrap().card.name == name)
}

/// P0's Saga with chapter `chapter` just triggered in the precombat main phase.
fn at_chapter(saga: OracleId, chapter: u32, setup: impl FnOnce(Scenario) -> Scenario) -> GameState {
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

// ---------------------------------------------------------------------------
// Cards

/// The Akroan War I steals a creature for as long as the Saga stays.
#[test]
fn the_akroan_war_steals_a_creature_while_the_saga_stays() {
    let s = Scenario::new()
        .hand(P0, &[THE_AKROAN_WAR, DISENCHANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(&s, P0, &THE_AKROAN_WAR, vec![], Payment::from_pool()));
    let s = answer_targets(&s, vec![Target::Object(bears)]);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let saga = s.find_on_battlefield(P0, &THE_AKROAN_WAR).unwrap();
    let s = cast_and_settle(&s, &DISENCHANT, vec![Target::Object(saga)]);
    assert_eq!(
        s.object(bears).unwrap().controller,
        P1,
        "control ends with the Saga"
    );
}

/// The Akroan War II: their creatures attack each combat if able.
#[test]
fn the_akroan_war_forces_their_creatures_to_attack() {
    let s = at_chapter(THE_AKROAN_WAR, 2, |sc| {
        sc.battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
    });
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let none = apply(
        &s,
        GameAction::declare_attackers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "the Bears attack if able");
    assert!(attack(&s, P1, &[bears], P0).object(bears).unwrap().tapped);
}

/// The Akroan War III: each tapped creature deals damage to itself.
#[test]
fn the_akroan_war_hurts_tapped_creatures() {
    let s = at_chapter(THE_AKROAN_WAR, 3, |sc| {
        sc.battlefield_tapped(P1, &[HILL_GIANT])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
    });
    let s = settle(&s);
    let giants: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Hill Giant")
        .collect();
    assert_eq!(giants.len(), 1, "only the tapped Giant died");
    assert!(!giants[0].tapped);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Aspect of Manticore: flash, +2/+0, first strike until end of turn.
#[test]
fn aspect_of_manticore_pumps_and_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ASPECT_OF_MANTICORE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &ASPECT_OF_MANTICORE, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(bears), Some(4), "the Aura stays");
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
}

/// Blood Aspirant: counters on a sacrifice; ping and "can't block".
#[test]
fn blood_aspirant_grows_and_pings() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOOD_ASPIRANT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let aspirant = s.find_on_battlefield(P0, &BLOOD_ASPIRANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[lions], P1);
    let i = ability_index(&s, aspirant, "deals 1 damage");
    let s = activate(
        &s,
        P0,
        aspirant,
        i,
        vec![Target::Object(giant)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(
        s.object(aspirant)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.object(giant).unwrap().damage, 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(block_refused(&s, P1, giant, lions), "can't block");
}

/// Careless Celebrant: 2 damage to an opposing creature when it dies.
#[test]
fn careless_celebrant_deals_damage_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CARELESS_CELEBRANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let celebrant = s.find_on_battlefield(P0, &CARELESS_CELEBRANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(celebrant)]);
    assert!(
        refused_targets(&s, vec![Target::Object(bears)]),
        "an opponent's"
    );
    let s = answer_targets(&s, vec![Target::Object(lions)]);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// Dreamshaper Shaman: pay and sacrifice at your end step for the next
/// nonland permanent from the library.
#[test]
fn dreamshaper_shaman_cheats_a_permanent_into_play() {
    let build = || {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    DREAMSHAPER_SHAMAN,
                    GRIZZLY_BEARS,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                ],
            )
            .library(P0, &[FOREST, ISLAND, HILL_GIANT, SAVANNAH_LIONS])
            .unknown_library(P1, 5)
            .build()
    };
    let s = advance_until(&build(), |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    let lands: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::tap(&lands)
        }),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        3,
        "Forest, Island on the bottom plus Lions"
    );
    // Declining does nothing.
    let s = advance_until(&build(), |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// Fateful End: 3 damage to any target, then scry 1.
#[test]
fn fateful_end_deals_three_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[FATEFUL_END])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_and_settle(&s, &FATEFUL_END, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Final Flare: sacrifice a creature or enchantment; 5 damage to a creature.
#[test]
fn final_flare_needs_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, RULE_OF_LAW])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FINAL_FLARE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let rule = s.find_on_battlefield(P0, &RULE_OF_LAW).unwrap();
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &FINAL_FLARE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &FINAL_FLARE,
            vec![Target::Object(angel)],
            pay(forest)
        )
        .is_err()
    );
    let with_creature = settle(&cast(
        &s,
        P0,
        &FINAL_FLARE,
        vec![Target::Object(angel)],
        pay(bears),
    ));
    assert!(
        with_creature
            .find_on_battlefield(P1, &SERRA_ANGEL)
            .is_none()
    );
    let with_aura = settle(&cast(
        &s,
        P0,
        &FINAL_FLARE,
        vec![Target::Object(angel)],
        pay(rule),
    ));
    assert!(with_aura.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Storm's Wrath: 4 damage to each creature and each planeswalker.
#[test]
fn storms_wrath_hits_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, test_jace())
        .hand(P0, &[STORMS_WRATH])
        .mana(P0, ManaType::Red, 4)
        .build();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 3);
    let s = cast_and_settle(&s, &STORMS_WRATH, vec![]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield_named(P1, "Test Jace").is_none());
}

/// Wrap in Flames: 1 damage to up to three creatures; they can't block.
#[test]
fn wrap_in_flames_pings_and_stops_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[WRAP_IN_FLAMES])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(
        &s,
        &WRAP_IN_FLAMES,
        vec![Target::Object(giant), Target::Object(lions)],
    );
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(block_refused(&s, P1, giant, bears));
    assert!(!block_refused(&s, P1, angel, bears), "not targeted");
}

/// Nyxborn Brute: a vanilla enchantment creature.
#[test]
fn nyxborn_brute_is_an_enchantment_creature() {
    let s = Scenario::new().battlefield(P0, &[NYXBORN_BRUTE]).build();
    let brute = s.find_on_battlefield(P0, &NYXBORN_BRUTE).unwrap();
    assert_eq!((s.power(brute), s.toughness(brute)), (Some(7), Some(3)));
    assert!(
        s.characteristics(brute)
            .unwrap()
            .has_type(CardType::Enchantment)
    );
}

/// Oread of Mountain's Blaze: {2}{R}, discard a card: draw a card.
#[test]
fn oread_of_mountains_blaze_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[OREAD_OF_MOUNTAINS_BLAZE])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let oread = s
        .find_on_battlefield(P0, &OREAD_OF_MOUNTAINS_BLAZE)
        .unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, oread, "Draw a card");
    let s = activate(
        &s,
        P0,
        oread,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Iroas's Blessing: 4 damage to an opposing creature or planeswalker; +1/+1.
#[test]
fn iroass_blessing_deals_four_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[IROASS_BLESSING])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &IROASS_BLESSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        refused_targets(&s, vec![Target::Object(bears)]),
        "an opponent's"
    );
    let s = answer_targets(&s, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Flummoxed Cyclops: can't block when two or more creatures attack.
#[test]
fn flummoxed_cyclops_stops_blocking_against_a_group() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FLUMMOXED_CYCLOPS])
            .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .build()
    };
    let s = build();
    let cyclops = s.find_on_battlefield(P0, &FLUMMOXED_CYCLOPS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s2 = settle(&attack(&s, P1, &[bears, lions], P0));
    let s2 = advance_until(&s2, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(block_refused(&s2, P0, cyclops, bears));
    let s1 = settle(&attack(&s, P1, &[bears], P0));
    let s1 = advance_until(&s1, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(!block_refused(&s1, P0, cyclops, bears), "a lone attacker");
}

/// Hero of the Games: spells that target it pump your team.
#[test]
fn hero_of_the_games_pumps_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_THE_GAMES, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hero = s.find_on_battlefield(P0, &HERO_OF_THE_GAMES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elsewhere = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(elsewhere.stack.len(), 1, "no trigger");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hero)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
}

/// Impending Doom: +3/+3, attacks each combat, 3 damage to its controller
/// when the creature dies.
#[test]
fn impending_doom_pumps_forces_attacks_and_punishes() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[IMPENDING_DOOM, DRAG_TO_THE_UNDERWORLD])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let doomed = cast_and_settle(&s, &IMPENDING_DOOM, vec![Target::Object(bears)]);
    assert_eq!(
        (doomed.power(bears), doomed.toughness(bears)),
        (Some(5), Some(5))
    );
    let atk = advance_until(&doomed, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let none = apply(
        &atk,
        GameAction::declare_attackers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "attacks each combat if able");
    let s = cast_and_settle(
        &doomed,
        &DRAG_TO_THE_UNDERWORLD,
        vec![Target::Object(bears)],
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 17, "its controller takes 3");
    assert_eq!(s.player(P0).life, 20);
}

/// Incendiary Oracle: firebreathing; creatures it damaged are exiled.
#[test]
fn incendiary_oracle_pumps_and_exiles_what_it_damaged() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INCENDIARY_ORACLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let oracle = s.find_on_battlefield(P0, &INCENDIARY_ORACLE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[oracle], P1);
    let i = ability_index(&s, oracle, "+1/+0");
    let s = settle(&activate(&s, P0, oracle, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(oracle), Some(3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, oracle);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(in_exile(&s, "Grizzly Bears"));
    assert!(!in_graveyard(&s, P1, "Grizzly Bears"));
    assert!(
        in_graveyard(&s, P0, "Incendiary Oracle"),
        "the Oracle just dies"
    );
}

/// Irreverent Revelers: destroy an artifact, or haste.
#[test]
fn irreverent_revelers_has_two_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[IRREVERENT_REVELERS])
            .battlefield(P1, &[SOUL_GUIDE_LANTERN, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = settle(&cast(
        &build(),
        P0,
        &IRREVERENT_REVELERS,
        vec![],
        Payment::from_pool(),
    ));
    let lantern = s.find_on_battlefield(P1, &SOUL_GUIDE_LANTERN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = option(&s, P0, 0);
    assert!(
        refused_targets(&s, vec![Target::Object(bears)]),
        "an artifact"
    );
    let s = answer_targets(&s, vec![Target::Object(lantern)]);
    assert!(s.find_on_battlefield(P1, &SOUL_GUIDE_LANTERN).is_none());

    let s = settle(&cast(
        &build(),
        P0,
        &IRREVERENT_REVELERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&option(&s, P0, 1));
    let revelers = s.find_on_battlefield(P0, &IRREVERENT_REVELERS).unwrap();
    assert!(s.has_keyword(revelers, Keyword::Haste));
}

/// Portent of Betrayal: threaten, untap, haste, scry 1.
#[test]
fn portent_of_betrayal_steals_for_the_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PORTENT_OF_BETRAYAL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &PORTENT_OF_BETRAYAL, vec![Target::Object(bears)]);
    let o = s.object(bears).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = keep_all(&s);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// Skophos Warleader: {R}, sacrifice another creature or enchantment.
#[test]
fn skophos_warleader_sacrifices_another_for_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[SKOPHOS_WARLEADER, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let leader = s.find_on_battlefield(P0, &SKOPHOS_WARLEADER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, leader, "Sacrifice another");
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, leader, i, vec![], pay(leader)).is_err(),
        "another"
    );
    assert!(
        activate(&s, P0, leader, i, vec![], pay(forest)).is_err(),
        "a creature or enchantment"
    );
    let s = settle(&activate(&s, P0, leader, i, vec![], pay(bears)).unwrap());
    assert_eq!(s.power(leader), Some(5));
    assert!(s.has_keyword(leader, Keyword::Menace));
}

/// Stampede Rider: +1/+1 at the beginning of combat with a power 4 creature.
#[test]
fn stampede_rider_needs_a_big_creature() {
    let at_combat = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[STAMPEDE_RIDER])
            .battlefield(P0, others)
            .build();
        let rider = s.find_on_battlefield(P0, &STAMPEDE_RIDER).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
        });
        (settle(&s), rider)
    };
    let (s, rider) = at_combat(&[SERRA_ANGEL]);
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(3), Some(4)));
    let (s, rider) = at_combat(&[HILL_GIANT]);
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(2), Some(3)));
}

/// Tectonic Giant: attack or being targeted gives a choice of damage or card.
#[test]
fn tectonic_giant_deals_damage_or_exiles_a_card_to_play() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TECTONIC_GIANT])
            .library(P0, &[MOUNTAIN, FOREST, ISLAND])
            .unknown_library(P1, 3)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P0, &TECTONIC_GIANT).unwrap();
    let s1 = attack(&s, P0, &[giant], P1);
    let s1 = settle(&option(&s1, P0, 0));
    assert_eq!(s1.player(P1).life, 17);

    let s2 = attack(&s, P0, &[giant], P1);
    let s2 = settle(&option(&s2, P0, 1));
    let mountain = s2
        .exile
        .iter()
        .copied()
        .find(|id| s2.object(*id).unwrap().card.name == "Mountain");
    let mountain = mountain.expect("exiled the top cards");
    let s2 = choose(&s2, P0, vec![mountain]);
    assert_eq!(s2.exile.len(), 2);
    assert_eq!(s2.player(P1).life, 20);
}

/// Tectonic Giant also triggers on an opponent's spell targeting it.
#[test]
fn tectonic_giant_triggers_on_being_targeted_by_an_opponents_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TECTONIC_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &TECTONIC_GIANT).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 0);
    assert_eq!(s.stack.len(), 2);
}

/// The Triumph of Anax: pump with the lore count; chapter IV fights.
#[test]
fn the_triumph_of_anax_pumps_then_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[THE_TRIUMPH_OF_ANAX])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &THE_TRIUMPH_OF_ANAX,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(3), "one lore counter");
    assert!(s.has_keyword(bears, Keyword::Trample));

    let fight = |opponent: Vec<Target>| {
        let s = at_chapter(THE_TRIUMPH_OF_ANAX, 4, |sc| {
            sc.battlefield(P0, &[HILL_GIANT])
                .battlefield(P1, &[SAVANNAH_LIONS])
        });
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let mut targets = vec![Target::Object(giant)];
        targets.extend(opponent);
        answer_targets(&s, targets)
    };
    let s = fight(vec![]);
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some(),
        "no fight without a second target"
    );
    let s2 = at_chapter(THE_TRIUMPH_OF_ANAX, 4, |sc| {
        sc.battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[SAVANNAH_LIONS])
    });
    let giant = s2.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s2.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s2 = answer_targets(&s2, vec![Target::Object(giant), Target::Object(lions)]);
    assert!(s2.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s2.object(giant).unwrap().damage, 2);
}

/// Underworld Fires: 1 damage to each creature and planeswalker; those that
/// would die this turn are exiled.
#[test]
fn underworld_fires_exiles_what_dies_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[UNDERWORLD_FIRES, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(&s, &UNDERWORLD_FIRES, vec![]);
    assert!(in_exile(&s, "Savannah Lions"));
    assert!(!in_graveyard(&s, P1, "Savannah Lions"));
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(
        in_exile(&s, "Grizzly Bears"),
        "dealt damage this way, dies later this turn"
    );
    let _ = angel;
}

/// Deathbellow War Cry: up to four Minotaurs with different names.
#[test]
fn deathbellow_war_cry_fetches_different_minotaurs() {
    let s = Scenario::new()
        .hand(P0, &[DEATHBELLOW_WAR_CRY])
        .library(
            P0,
            &[
                ANABA_SHAMAN,
                ANABA_SHAMAN,
                ANABA_BODYGUARD,
                CANYON_MINOTAUR,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = cast_and_settle(&s, &DEATHBELLOW_WAR_CRY, vec![]);
    let named = |name: &str| -> Vec<ObjectId> {
        s.player(P0)
            .library
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name == name)
            .collect()
    };
    let shamans = named("Anaba Shaman");
    let bodyguard = named("Anaba Bodyguard")[0];
    let canyon = named("Canyon Minotaur")[0];
    let forest = named("Forest")[0];
    let refused = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(vec![shamans[0], shamans[1]]), "different names");
    assert!(refused(vec![forest]), "Minotaurs only");
    let s = choose(&s, P0, vec![shamans[0], bodyguard, canyon]);
    assert_eq!(s.permanents().filter(|o| o.controller == P0).count(), 3);
    assert_eq!(
        s.player(P0).library.len(),
        2,
        "one Shaman and the Forest, shuffled"
    );
}

/// Purphoros, Bronze-Blooded: a God with haste for the rest and a cheat.
#[test]
fn purphoros_bronze_blooded_gives_haste_and_cheats_creatures_in() {
    let s = Scenario::new()
        .battlefield(P0, &[PURPHOROS_BRONZE_BLOODED, GRIZZLY_BEARS])
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 3)
        .build();
    let purphoros = s
        .find_on_battlefield(P0, &PURPHOROS_BRONZE_BLOODED)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        !s.characteristics(purphoros)
            .unwrap()
            .has_type(CardType::Creature)
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(purphoros, Keyword::Haste));
    let i = ability_index(&s, purphoros, "red creature card");
    let s = activate(&s, P0, purphoros, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    let bears_in_hand = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bears_in_hand],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "a green creature card");
    let s = settle(&choose(&s, P0, vec![giant]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = through_end_step(&s);
    assert!(
        s.find_on_battlefield(P0, &HILL_GIANT).is_none(),
        "sacrificed"
    );
}

/// Purphoros is a creature with devotion to red of five or more.
#[test]
fn purphoros_bronze_blooded_is_a_creature_with_enough_devotion() {
    let build = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[PURPHOROS_BRONZE_BLOODED])
            .battlefield(P0, others)
            .build();
        let purphoros = s
            .find_on_battlefield(P0, &PURPHOROS_BRONZE_BLOODED)
            .unwrap();
        s.characteristics(purphoros)
            .unwrap()
            .has_type(CardType::Creature)
    };
    // {4}{R} (1), Anax {1}{R}{R} (2) and Nyxborn Brute {3}{R}{R} (2): five.
    assert!(!build(&[ANAX_HARDENED_IN_THE_FORGE]));
    assert!(build(&[ANAX_HARDENED_IN_THE_FORGE, NYXBORN_BRUTE]));
}

/// Omen of the Forge: flash, 2 damage to any target; {2}{R}, sacrifice: scry 2.
#[test]
fn omen_of_the_forge_deals_two_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[OMEN_OF_THE_FORGE])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &OMEN_OF_THE_FORGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 18);
    let omen = s.find_on_battlefield(P0, &OMEN_OF_THE_FORGE).unwrap();
    let i = ability_index(&s, omen, "Scry 2");
    let s = settle(&activate(&s, P0, omen, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &OMEN_OF_THE_FORGE).is_none());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// P1's turn: P1 casts a Bolt at P0 and passes, so P0 holds priority with
/// two Bolts in hand and `battlefield` in play.
fn on_their_turn(battlefield: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, battlefield)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    act(&s, GameAction::pass(P1))
}

/// Arena Trickster: a counter for the first spell on each opponent's turn only.
#[test]
fn arena_trickster_counts_only_the_first_spell_on_their_turn() {
    let s = on_their_turn(&[ARENA_TRICKSTER]);
    let trickster = s.find_on_battlefield(P0, &ARENA_TRICKSTER).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 4, "their Bolt, ours, one trigger, ours");
    let s = settle(&s);
    assert_eq!(
        s.object(trickster)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // On your own turn it doesn't count.
    let own = Scenario::new()
        .battlefield(P0, &[ARENA_TRICKSTER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let trickster = own.find_on_battlefield(P0, &ARENA_TRICKSTER).unwrap();
    let own = cast_and_settle(&own, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(
        own.object(trickster)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Dreamstalker Manticore: 1 damage for the first spell on their turn only.
#[test]
fn dreamstalker_manticore_pings_on_the_first_spell_on_their_turn() {
    let s = on_their_turn(&[DREAMSTALKER_MANTICORE]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.pending.is_none(), "not the second spell");
    assert_eq!(s.stack.len(), 4, "their Bolt, ours, the ping, ours");
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 13, "two Bolts and one ping");
}

/// Heroes of the Revel: a Satyr that can't block; pumps when targeted.
#[test]
fn heroes_of_the_revel_makes_a_satyr_and_pumps_when_targeted() {
    let s = Scenario::new()
        .hand(P0, &[HEROES_OF_THE_REVEL, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &HEROES_OF_THE_REVEL, vec![]);
    let satyr = s.find_on_battlefield_named(P0, "Satyr Token").unwrap();
    assert_eq!((s.power(satyr), s.toughness(satyr)), (Some(1), Some(1)));
    let heroes = s.find_on_battlefield(P0, &HEROES_OF_THE_REVEL).unwrap();
    let other = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(other.stack.len(), 1, "not aimed at the Heroes");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(heroes)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
}

/// Anax: power is devotion to red; one Satyr for a death, two for a big creature.
#[test]
fn anax_makes_satyrs_when_creatures_die() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[ANAX_HARDENED_IN_THE_FORGE])
            .battlefield(P0, others)
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build(&[SAVANNAH_LIONS]);
    let anax = s
        .find_on_battlefield(P0, &ANAX_HARDENED_IN_THE_FORGE)
        .unwrap();
    assert_eq!(
        (s.power(anax), s.toughness(anax)),
        (Some(2), Some(3)),
        "Anax {{R}}{{R}}"
    );
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let count = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Satyr Token")
            .count()
    };
    let s1 = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    assert_eq!(count(&s1), 1);
    // The token dying doesn't trigger it again.
    let satyr = s1.find_on_battlefield_named(P0, "Satyr Token").unwrap();
    let s1 = cast_and_settle(&s1, &LIGHTNING_BOLT, vec![Target::Object(satyr)]);
    assert_eq!(count(&s1), 0);
    // Anax himself dying: a Satyr.
    let sa = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(anax)]);
    assert_eq!(count(&sa), 1);
    // Power 4 or greater: two.
    let big = build(&[NYXBORN_BRUTE]);
    let brute = big.find_on_battlefield(P0, &NYXBORN_BRUTE).unwrap();
    let big = cast_and_settle(&big, &LIGHTNING_BOLT, vec![Target::Object(brute)]);
    assert_eq!(count(&big), 2, "power 7");
}

/// Purphoros's Intervention: an X/1 trampling hasty Elemental, or twice X damage.
#[test]
fn purphoross_intervention_has_two_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PURPHOROSS_INTERVENTION])
            .battlefield(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &PURPHOROSS_INTERVENTION).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .mode(Some(0))
            .payment(Payment::from_pool())
            .build(),
    ));
    let elemental = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(2), Some(1))
    );
    assert!(s.has_keyword(elemental, Keyword::Trample));
    assert!(s.has_keyword(elemental, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Elemental Token").is_none(),
        "sacrificed"
    );

    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &PURPHOROSS_INTERVENTION).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(angel)])
            .x(2)
            .mode(Some(1))
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "twice X is 4"
    );
}

/// Pays an escape cost from the pool, exiling `exiled` (rule 702.138a).
fn escape_paying(exiled: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

/// The cards in P0's graveyard other than `but`, the first `n` of them.
fn escape_others(s: &GameState, but: ObjectId, n: usize) -> Vec<ObjectId> {
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != but)
        .collect();
    others[..n].to_vec()
}

/// Escapes `card` from P0's graveyard with `n` other cards exiled, then
/// resolves the stack while nothing is asked.
fn escape_and_resolve(s: &GameState, card: &OracleId, n: usize, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).expect("in the graveyard");
    let exiled = escape_others(s, id, n);
    let mut s =
        cast_from(s, P0, id, targets, escape_paying(&exiled)).unwrap_or_else(|e| panic!("{e}"));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

const ESCAPE_FILLER: [OracleId; 8] = [
    FOREST, ISLAND, SWAMP, MOUNTAIN, FOREST, ISLAND, SWAMP, MOUNTAIN,
];

/// Phoenix of Ash: "Escape—{2}{R}{R}, Exile three other cards ... escapes
/// with a +1/+1 counter on it."
#[test]
fn phoenix_of_ash_escapes_with_a_counter() {
    let s = Scenario::new()
        .graveyard(P0, &[PHOENIX_OF_ASH])
        .graveyard(P0, &ESCAPE_FILLER[..3])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = escape_and_resolve(&s, &PHOENIX_OF_ASH, 3, vec![]);
    let phoenix = s.find_on_battlefield(P0, &PHOENIX_OF_ASH).unwrap();
    assert_eq!(s.power(phoenix), Some(3));
    assert!(s.has_keyword(phoenix, Keyword::Haste));
}

/// Ox of Agonas: "When this creature enters, discard your hand, then draw
/// three cards. Escape—{R}{R}, Exile eight other cards."
#[test]
fn ox_of_agonas_escapes_and_refills_the_hand() {
    let s = Scenario::new()
        .graveyard(P0, &[OX_OF_AGONAS])
        .graveyard(P0, &ESCAPE_FILLER)
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = escape_and_resolve(&s, &OX_OF_AGONAS, 8, vec![]);
    let ox = s.find_on_battlefield(P0, &OX_OF_AGONAS).unwrap();
    assert_eq!(s.power(ox), Some(5));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "discarded"
    );
}

/// Underworld Breach: "Each nonland card in your graveyard has escape. The
/// escape cost is equal to the card's mana cost plus exile three other
/// cards from your graveyard. At the beginning of the end step, sacrifice
/// this enchantment."
#[test]
fn underworld_breach_grants_escape_then_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERWORLD_BREACH])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &ESCAPE_FILLER[..3])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = escape_and_resolve(&s, &GRIZZLY_BEARS, 3, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // A land card doesn't get it.
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &UNDERWORLD_BREACH).is_none());
}

/// Escape Velocity: "Enchanted creature gets +1/+0 and has haste."
#[test]
fn escape_velocity_escapes_onto_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[ESCAPE_VELOCITY])
        .graveyard(P0, &ESCAPE_FILLER[..2])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = escape_and_resolve(&s, &ESCAPE_VELOCITY, 2, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Underworld Rage-Hound: "escapes with a +1/+1 counter on it."
#[test]
fn underworld_rage_hound_escapes_with_a_counter() {
    let s = Scenario::new()
        .graveyard(P0, &[UNDERWORLD_RAGE_HOUND])
        .graveyard(P0, &ESCAPE_FILLER[..3])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = escape_and_resolve(&s, &UNDERWORLD_RAGE_HOUND, 3, vec![]);
    let hound = s.find_on_battlefield(P0, &UNDERWORLD_RAGE_HOUND).unwrap();
    assert_eq!(s.power(hound), Some(4));
}

/// Storm Herald: Auras from your graveyard return attached to creatures you
/// control, then are exiled at the beginning of your next end step.
#[test]
fn storm_herald_returns_auras_until_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .graveyard(P0, &[ESCAPE_VELOCITY])
        .hand(P0, &[STORM_HERALD])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &STORM_HERALD, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let aura = s.find_in_graveyard(P0, &ESCAPE_VELOCITY).unwrap();
    let mut s = choose(&s, P0, vec![aura]);
    if let Some(Decision::ChooseEnchanted { candidates, .. }) = s.pending.clone() {
        assert!(!candidates.contains(&s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap()));
        s = choose(&s, P0, vec![bears]);
    }
    assert_eq!(s.power(bears), Some(3), "+1/+0 from the returned Aura");
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &ESCAPE_VELOCITY).is_none());
    assert!(
        s.find_in_graveyard(P0, &ESCAPE_VELOCITY).is_none(),
        "exiled"
    );
}

/// Skophos Maze-Warden: "Whenever another creature becomes the target of an
/// ability of a land you control named Labyrinth of Skophos, you may have
/// this creature fight that creature."
#[test]
fn skophos_maze_warden_fights_what_the_labyrinth_targets() {
    let labyrinth = CardDefinition::land(OracleId::new("test-labyrinth"), "Labyrinth of Skophos")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 0, 0),
            )
            .with_text("{T}: Target creature gets +0/+0 until end of turn."),
        );
    let s = Scenario::new()
        .battlefield(P0, &[SKOPHOS_MAZE_WARDEN])
        .permanent(P0, labyrinth)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lab = s
        .find_on_battlefield_named(P0, "Labyrinth of Skophos")
        .unwrap();
    let s = activate(
        &s,
        P0,
        lab,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the Warden's trigger is on the stack");
    let mut s = resolve_top(&s);
    if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s = option(&s, P0, 1);
    }
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "fought and died: {:?}",
        s.pending
    );
}

/// Satyr's Cunning: a Satyr that can't block; escape for {2}{R} and two cards.
#[test]
fn satyrs_cunning_makes_a_satyr_and_escapes() {
    let s = Scenario::new()
        .hand(P0, &[SATYRS_CUNNING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_and_settle(&s, &SATYRS_CUNNING, vec![]);
    assert!(s.find_on_battlefield_named(P0, "Satyr Token").is_some());

    let s = Scenario::new()
        .graveyard(P0, &[SATYRS_CUNNING, FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_graveyard(P0, &SATYRS_CUNNING).unwrap();
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != card)
        .collect();
    let escape = |exiled: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, card, vec![], escape(&others[..1])).is_err(),
        "two other cards are exiled"
    );
    let s = settle(&cast_from(&s, P0, card, vec![], escape(&others[..2])).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Satyr Token").is_some());
    assert_eq!(s.exile.len(), 2, "two exiled as a cost");
    assert!(
        s.find_in_graveyard(P0, &SATYRS_CUNNING).is_some(),
        "back in the graveyard"
    );
}
