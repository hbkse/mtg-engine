//! Behaviour tests for the red Rise of the Eldrazi (ROE) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// World at War: "After the second main phase this turn, there's an
/// additional combat phase followed by an additional main phase. At the
/// beginning of that combat, untap all creatures that attacked this turn."
/// Rulings: unlike Relentless Assault the attackers untap only as the new
/// combat begins, after the second main phase; rebound exiles it.
#[test]
fn world_at_war_adds_a_combat_after_the_second_main_phase() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[WORLD_AT_WAR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN; 5])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WORLD_AT_WAR,
        vec![],
        Payment::tap(&mountains),
    ));
    exiled(&s, &WORLD_AT_WAR); // rebound
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(
        s.object(bears).unwrap().tapped,
        "still tapped in the second main phase"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.number, 1);
    assert!(
        !s.object(bears).unwrap().tapped,
        "untapped as the new combat began"
    );
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
}

fn level_up(s: &GameState, id: ObjectId) -> GameState {
    let i = ability_index(s, id, "Level up");
    resolve_top(&activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap())
}

/// Brimstone Mage: no ping below level 1; LEVEL 1-2 2/3 deals 1; LEVEL 3+
/// 2/4 deals 3.
#[test]
fn brimstone_mage_bands_grant_their_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIMSTONE_MAGE])
        .mana(P0, ManaType::Red, 12)
        .build();
    let id = s.find_on_battlefield(P0, &BRIMSTONE_MAGE).unwrap();
    let pings = |s: &GameState| {
        s.abilities_of(id)
            .iter()
            .filter(|a| matches!(a, Ability::Activated(a) if a.text.as_deref().is_some_and(|t| t.contains("damage"))))
            .count()
    };
    assert_eq!(pings(&s), 0);
    let s = level_up(&s, id);
    assert_eq!(s.toughness(id), Some(3));
    let i = ability_index(&s, id, "deals 1 damage");
    let pinged = resolve_top(
        &activate(&s, P0, id, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(pinged.player(P1).life, 19);
    let s = level_up(&level_up(&s, id), id);
    assert_eq!(s.toughness(id), Some(4));
    assert_eq!(pings(&s), 1);
    let i = ability_index(&s, id, "deals 3 damage");
    let s = resolve_top(
        &activate(&s, P0, id, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn level_counter() -> CounterKind {
    CounterKind::Named("level".into())
}

fn spawn(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Eldrazi Spawn Token")
        .count()
}

/// Akoum Boulderfoot: when it enters, 1 damage to any target.
#[test]
fn akoum_boulderfoot_pings_on_entering() {
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[AKOUM_BOULDERFOOT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &AKOUM_BOULDERFOOT,
        vec![],
        Payment::from_pool(),
    ));
    let a = choose_targets(&t, P0, vec![Target::Player(P1)]);
    assert_eq!(settle(&a).player(P1).life, 19);
    let b = choose_targets(&t, P0, vec![Target::Object(elves)]);
    assert!(
        settle(&b)
            .find_on_battlefield(P1, &LLANOWAR_ELVES)
            .is_none()
    );
}

/// Battle Rampart: defender; {T}: target creature gains haste until end of
/// turn.
#[test]
fn battle_rampart_gives_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_RAMPART])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let t = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = t.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let rampart = t.find_on_battlefield(P0, &BATTLE_RAMPART).unwrap();
    assert!(t.has_keyword(rampart, Keyword::Defender));
    // Summoning sick: can't attack yet.
    let a = to_declare_attackers(&t);
    assert!(try_declare_attack(&a, P0, &[bears], P1).is_err());
    let i = ability_index(&t, rampart, "haste");
    let h = settle(
        &activate(
            &t,
            P0,
            rampart,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(h.has_keyword(bears, Keyword::Haste));
    let a = to_declare_attackers(&h);
    assert!(try_declare_attack(&a, P0, &[bears], P1).is_ok());
}

/// Brood Birthing: three Eldrazi Spawn if you control one, else one.
#[test]
fn brood_birthing_counts_spawn_on_resolution() {
    let s = Scenario::new()
        .hand(P0, &[BROOD_BIRTHING, EMRAKULS_HATCHER])
        .mana(P0, ManaType::Red, 7)
        .build();
    let alone = Scenario::new()
        .hand(P0, &[BROOD_BIRTHING])
        .mana(P0, ManaType::Red, 2)
        .build();
    let t = resolve_top(&cast(
        &alone,
        P0,
        &BROOD_BIRTHING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(spawn(&t, P0), 1);
    let t = settle(&resolve_top(&cast(
        &s,
        P0,
        &EMRAKULS_HATCHER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(spawn(&t, P0), 3);
    let t = resolve_top(&cast(&t, P0, &BROOD_BIRTHING, vec![], Payment::from_pool()));
    assert_eq!(spawn(&t, P0), 6);
}

/// Conquering Manticore: flying; when it enters, steal an opponent's
/// creature for the turn, untapped and hasty; it goes back afterwards.
#[test]
fn conquering_manticore_steals_a_creature_for_the_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[CONQUERING_MANTICORE])
        .mana(P0, ManaType::Red, 6)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &CONQUERING_MANTICORE,
        vec![],
        Payment::from_pool(),
    ));
    let t = choose_targets(&t, P0, vec![Target::Object(giant)]);
    let t = settle(&t);
    let m = t.find_on_battlefield(P0, &CONQUERING_MANTICORE).unwrap();
    assert!(t.has_keyword(m, Keyword::Flying));
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(!t.object(giant).unwrap().tapped);
    assert!(t.has_keyword(giant, Keyword::Haste));
    let a = to_declare_attackers(&t);
    assert!(try_declare_attack(&a, P0, &[giant], P1).is_ok());
    let turn = t.turn.number;
    let u = advance_until(&t, |x| x.turn.number > turn);
    assert!(u.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Devastating Summons: sacrifice X lands, create two X/X red Elementals
/// (X may be 0).
#[test]
fn devastating_summons_makes_two_big_elementals() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST, GRIZZLY_BEARS])
        .hand(P0, &[DEVASTATING_SUMMONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pay = |lands: &[ObjectId]| Payment {
        additional: lands
            .iter()
            .map(|l| AdditionalCost::Sacrifice(*l))
            .collect(),
        ..Payment::from_pool()
    };
    // A nonland can't be sacrificed for it.
    assert!(try_cast_x(&s, 1, pay(&[bears])).is_err());
    let t = settle(&resolve_top(&try_cast_x(&s, 2, pay(&lands[..2])).unwrap()));
    let elementals: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Elemental Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(elementals.len(), 2);
    for e in &elementals {
        assert_eq!((t.power(*e), t.toughness(*e)), (Some(2), Some(2)));
        assert_eq!(t.characteristics(*e).unwrap().colors, vec![Color::Red]);
    }
    assert_eq!(
        t.permanents()
            .filter(|o| o.card.types.contains(&CardType::Land))
            .count(),
        1
    );
    // X = 0: two 0/0 tokens that die.
    let t = settle(&resolve_top(&try_cast_x(&s, 0, pay(&[])).unwrap()));
    assert_eq!(
        t.permanents()
            .filter(|o| o.card.name == "Elemental Token")
            .count(),
        0
    );
}

fn try_cast_x(s: &GameState, x: u32, payment: Payment) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &DEVASTATING_SUMMONS).unwrap();
    apply(
        s,
        GameAction::cast(P0, card).x(x).payment(payment).build(),
        &ApplyFlags::NONE,
    )
}

/// Disaster Radius: reveal a creature card from your hand; damage equal to
/// its mana value to each creature your opponents control.
#[test]
fn disaster_radius_uses_the_revealed_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[DISASTER_RADIUS, HILL_GIANT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let revealed = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let reveal = Payment {
        additional: vec![AdditionalCost::Reveal(revealed)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &DISASTER_RADIUS, vec![], Payment::from_pool()).is_err());
    let t = resolve_top(&try_cast(&s, P0, &DISASTER_RADIUS, vec![], reveal).unwrap());
    // The Hill Giant costs {3}{R}: four damage.
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.object(bears).unwrap().damage, 0);
    let _ = angel;
}

/// Emrakul's Hatcher: three Eldrazi Spawn tokens.
#[test]
fn emrakuls_hatcher_makes_three_spawn() {
    let s = Scenario::new()
        .hand(P0, &[EMRAKULS_HATCHER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let t = settle(&resolve_top(&cast(
        &s,
        P0,
        &EMRAKULS_HATCHER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(spawn(&t, P0), 3);
}

/// Explosive Revelation: reveal until a nonland card; damage equal to its
/// mana value to the target; it goes to your hand, the lands to the bottom.
#[test]
fn explosive_revelation_reveals_until_a_nonland() {
    let s = Scenario::new()
        .hand(P0, &[EXPLOSIVE_REVELATION])
        .library(P0, &[FOREST, MOUNTAIN, HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let t = settle(&t);
    // The two lands go to the bottom in an order of your choice.
    let t = match t.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&t, P0, cards),
        other => panic!("expected the ordering, got {other:?}"),
    };
    assert_eq!(t.player(P1).life, 16);
    assert!(t.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(t.player(P0).library.len(), 3);
    // The revealed lands are at the bottom, Island on top.
    let names: Vec<String> = t
        .player(P0)
        .library
        .iter()
        .map(|id| t.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, vec!["Island", "Forest", "Mountain"]);
    // All lands: no damage.
    let lands = Scenario::new()
        .hand(P0, &[EXPLOSIVE_REVELATION])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let t = settle(&resolve_top(&cast(
        &lands,
        P0,
        &EXPLOSIVE_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    let t = match t.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&t, P0, cards),
        _ => t,
    };
    assert_eq!(t.player(P1).life, 20);
    assert_eq!(t.player(P0).library.len(), 2);
}

/// Fissure Vent: choose one or both: destroy target artifact; destroy
/// target nonbasic land.
#[test]
fn fissure_vent_chooses_one_or_both_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[SHORT_SWORD, ALCHEMISTS_REFUGE, FOREST])
        .hand(P0, &[FISSURE_VENT, FISSURE_VENT, FISSURE_VENT])
        .mana(P0, ManaType::Red, 15)
        .build();
    let sword = s.find_on_battlefield(P1, &SHORT_SWORD).unwrap();
    let refuge = s.find_on_battlefield(P1, &ALCHEMISTS_REFUGE).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let vent = |s: &GameState, modes: Vec<usize>, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &FISSURE_VENT).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // A basic land isn't a legal target.
    assert!(vent(&s, vec![1], vec![Target::Object(forest)]).is_err());
    let t = resolve_top(&vent(&s, vec![0], vec![Target::Object(sword)]).unwrap());
    assert!(t.find_on_battlefield(P1, &SHORT_SWORD).is_none());
    assert!(t.find_on_battlefield(P1, &ALCHEMISTS_REFUGE).is_some());
    let t = resolve_top(&vent(&s, vec![1], vec![Target::Object(refuge)]).unwrap());
    assert!(t.find_on_battlefield(P1, &ALCHEMISTS_REFUGE).is_none());
    assert!(t.find_on_battlefield(P1, &SHORT_SWORD).is_some());
    let t = resolve_top(
        &vent(
            &s,
            vec![0, 1],
            vec![Target::Object(sword), Target::Object(refuge)],
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P1, &SHORT_SWORD).is_none());
    assert!(t.find_on_battlefield(P1, &ALCHEMISTS_REFUGE).is_none());
    assert!(t.find_on_battlefield(P1, &FOREST).is_some());
}

/// Flame Slash: 4 damage to target creature.
#[test]
fn flame_slash_deals_four() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[FLAME_SLASH, FLAME_SLASH])
        .mana(P0, ManaType::Red, 2)
        .build();
    for (c, dead) in [(SERRA_ANGEL, true), (HILL_GIANT, true)] {
        let id = s.find_on_battlefield(P1, &c).unwrap();
        let t = resolve_top(&cast(
            &s,
            P0,
            &FLAME_SLASH,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        assert_eq!(t.find_on_battlefield(P1, &c).is_none(), dead);
    }
}

/// Forked Bolt: 2 damage divided among one or two targets, divided as cast.
#[test]
fn forked_bolt_divides_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .hand(P0, &[FORKED_BOLT, FORKED_BOLT, FORKED_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // 1 + 1: kills the Elves, marks the Bears.
    let t = resolve_top(&cast(
        &s,
        P0,
        &FORKED_BOLT,
        vec![Target::Object(elves), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert_eq!(t.object(bears).unwrap().damage, 1);
    // 2 to one target (repeated).
    let t = resolve_top(&cast(
        &s,
        P0,
        &FORKED_BOLT,
        vec![Target::Object(bears), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // A player and a creature.
    let t = resolve_top(&cast(
        &s,
        P0,
        &FORKED_BOLT,
        vec![Target::Player(P1), Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 19);
    assert!(t.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
}

/// Grotag Siege-Runner: {R}, sacrifice it: destroy a creature with defender
/// and deal 2 damage to its controller.
#[test]
fn grotag_siege_runner_destroys_a_defender() {
    let s = Scenario::new()
        .battlefield(P0, &[GROTAG_SIEGE_RUNNER])
        .battlefield(P1, &[OGRE_SENTRY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let runner = s.find_on_battlefield(P0, &GROTAG_SIEGE_RUNNER).unwrap();
    let sentry = s.find_on_battlefield(P1, &OGRE_SENTRY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, runner, "Destroy target creature with defender");
    assert!(
        activate(
            &s,
            P0,
            runner,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(
        &activate(
            &s,
            P0,
            runner,
            i,
            vec![Target::Object(sentry)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P0, &GROTAG_SIEGE_RUNNER).is_none());
    assert!(t.find_on_battlefield(P1, &OGRE_SENTRY).is_none());
    assert_eq!(t.player(P1).life, 18);
}

/// Hellion Eruption: sacrifice all your creatures, then create that many
/// 4/4 red Hellions.
#[test]
fn hellion_eruption_replaces_creatures_with_hellions() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[HELLION_ERUPTION])
        .mana(P0, ManaType::Red, 6)
        .build();
    let t = settle(&resolve_top(&cast(
        &s,
        P0,
        &HELLION_ERUPTION,
        vec![],
        Payment::from_pool(),
    )));
    let hellions: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Hellion Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(hellions.len(), 3);
    assert_eq!(
        (t.power(hellions[0]), t.toughness(hellions[0])),
        (Some(4), Some(4))
    );
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
    assert!(t.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Kargan Dragonlord: level 4-7 a 4/4 flier; level 8+ an 8/8 flying
/// trampler with {R}: +1/+0.
#[test]
fn kargan_dragonlord_levels() {
    let at = |level: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[KARGAN_DRAGONLORD])
            .counters(P0, &KARGAN_DRAGONLORD, level_counter(), level)
            .mana(P0, ManaType::Red, 2)
            .build();
        let k = s.find_on_battlefield(P0, &KARGAN_DRAGONLORD).unwrap();
        (
            (s.power(k), s.toughness(k)),
            s.has_keyword(k, Keyword::Flying),
            s.has_keyword(k, Keyword::Trample),
        )
    };
    assert_eq!(at(0), ((Some(2), Some(2)), false, false));
    assert_eq!(at(3), ((Some(2), Some(2)), false, false));
    assert_eq!(at(4), ((Some(4), Some(4)), true, false));
    assert_eq!(at(7), ((Some(4), Some(4)), true, false));
    assert_eq!(at(8), ((Some(8), Some(8)), true, true));
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_DRAGONLORD])
        .counters(P0, &KARGAN_DRAGONLORD, level_counter(), 8)
        .mana(P0, ManaType::Red, 2)
        .build();
    let k = s.find_on_battlefield(P0, &KARGAN_DRAGONLORD).unwrap();
    let i = ability_index(&s, k, "+1/+0");
    let t = settle(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
    let t = settle(&activate(&t, P0, k, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.power(k), Some(10));
}

/// Kiln Fiend: +3/+0 whenever you cast an instant or sorcery spell.
#[test]
fn kiln_fiend_grows_with_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[KILN_FIEND])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let k = s.find_on_battlefield(P0, &KILN_FIEND).unwrap();
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(settle(&creature).power(k), Some(1));
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The trigger resolves before the spell does.
    let t = resolve_top(&t);
    assert_eq!(t.power(k), Some(4));
    assert_eq!(t.player(P1).life, 20);
}

/// Lagac Lizard and Ogre Sentry: a vanilla 3/3 and a 3/3 defender.
#[test]
fn vanilla_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[LAGAC_LIZARD, OGRE_SENTRY])
        .build();
    let l = s.find_on_battlefield(P0, &LAGAC_LIZARD).unwrap();
    let o = s.find_on_battlefield(P0, &OGRE_SENTRY).unwrap();
    assert_eq!((s.power(l), s.toughness(l)), (Some(3), Some(3)));
    assert_eq!((s.power(o), s.toughness(o)), (Some(3), Some(3)));
    assert!(s.has_keyword(o, Keyword::Defender));
    assert!(!s.has_keyword(l, Keyword::Defender));
}

/// Lavafume Invoker: {8}: creatures you control get +3/+0 until end of turn.
#[test]
fn lavafume_invoker_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[LAVAFUME_INVOKER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let inv = s.find_on_battlefield(P0, &LAVAFUME_INVOKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, inv, "+3/+0");
    let t = settle(&activate(&s, P0, inv, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.power(inv), Some(5));
    assert_eq!(t.power(bears), Some(5));
    assert_eq!(t.power(giant), Some(3));
}

/// Lord of Shatterskull Pass: a 6/6 from level 1; at level 6+ its attack
/// deals 6 damage to each creature the defending player controls.
#[test]
fn lord_of_shatterskull_pass_levels_and_blasts() {
    let build = |level: u32| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LORD_OF_SHATTERSKULL_PASS, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .counters(P0, &LORD_OF_SHATTERSKULL_PASS, level_counter(), level)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let size = |level: u32| {
        let s = build(level);
        let l = s
            .find_on_battlefield(P0, &LORD_OF_SHATTERSKULL_PASS)
            .unwrap();
        (s.power(l), s.toughness(l))
    };
    assert_eq!(size(0), (Some(3), Some(3)));
    assert_eq!(size(1), (Some(6), Some(6)));
    assert_eq!(size(5), (Some(6), Some(6)));
    for (level, blasted) in [(5, false), (6, true)] {
        let s = build(level);
        let l = s
            .find_on_battlefield(P0, &LORD_OF_SHATTERSKULL_PASS)
            .unwrap();
        let t = settle(&attack(&s, P0, &[l], P1));
        assert_eq!(
            t.find_on_battlefield(P1, &HILL_GIANT).is_none(),
            blasted,
            "level {level}"
        );
        assert_eq!(
            t.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
            blasted,
            "level {level}"
        );
        assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    }
}

/// Lust for War: the enchanted creature attacks each combat if able, and
/// whenever it becomes tapped its controller takes 3.
#[test]
fn lust_for_war_forces_attacks_and_burns_on_tapping() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &LUST_FOR_WAR, P1, &HILL_GIANT)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let a = to_declare_attackers(&s);
    assert!(try_declare_attack(&a, P1, &[], P0).is_err());
    let t = settle(&attack(&a, P1, &[giant], P0));
    assert_eq!(t.player(P1).life, 17);
    assert_eq!(t.player(P0).life, 20);
}

/// Magmaw: {1}, sacrifice a nonland permanent: 1 damage to any target (it
/// may sacrifice itself).
#[test]
fn magmaw_sacrifices_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGMAW, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let m = s.find_on_battlefield(P0, &MAGMAW).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, m, "Sacrifice a nonland permanent");
    let pay = |victim: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, m, i, vec![Target::Player(P1)], pay(forest)).is_err());
    let t = settle(&activate(&s, P0, m, i, vec![Target::Player(P1)], pay(bears)).unwrap());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(t.player(P1).life, 19);
    let t = settle(&activate(&t, P0, m, i, vec![Target::Player(P1)], pay(m)).unwrap());
    assert!(t.find_on_battlefield(P0, &MAGMAW).is_none());
    assert_eq!(t.player(P1).life, 18);
}

/// Rage Nimbus: defender, flying; {1}{R}: target creature attacks this turn
/// if able.
#[test]
fn rage_nimbus_forces_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGE_NIMBUS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let nimbus = s.find_on_battlefield(P0, &RAGE_NIMBUS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(nimbus, Keyword::Defender) && s.has_keyword(nimbus, Keyword::Flying));
    let i = ability_index(&s, nimbus, "attacks this turn");
    let t = settle(
        &activate(
            &s,
            P0,
            nimbus,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let a = to_declare_attackers(&t);
    assert!(try_declare_attack(&a, P0, &[], P1).is_err());
    assert!(try_declare_attack(&a, P0, &[bears], P1).is_ok());
}

/// Raid Bombardment: each attacking creature you control with power 2 or
/// less deals 1 damage to the player it attacks, separately.
#[test]
fn raid_bombardment_pings_per_small_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[RAID_BOMBARDMENT, GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT],
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ids: Vec<ObjectId> = [GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let t = settle(&attack(&s, P0, &ids, P1));
    // Bears and Lions trigger; the 3-power Giant doesn't.
    assert_eq!(t.player(P1).life, 18);
}

/// Rapacious One: trample; combat damage to a player makes that many Eldrazi
/// Spawn.
#[test]
fn rapacious_one_makes_spawn_from_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[RAPACIOUS_ONE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let r = s.find_on_battlefield(P0, &RAPACIOUS_ONE).unwrap();
    assert!(s.has_keyword(r, Keyword::Trample));
    let t = settle(&hit_unblocked(&s, r));
    assert_eq!(t.player(P1).life, 15);
    assert_eq!(spawn(&t, P0), 5);
}

// ----- Rulings ------------------------------------------------------------

/// Raid Bombardment (rulings): the attacker leaving the battlefield before
/// the trigger resolves still has the player it was attacking dealt 1
/// damage; and the power is checked only as it triggers.
#[test]
fn raid_bombardment_after_the_attacker_leaves_or_grows() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAID_BOMBARDMENT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[MURDER, GIANT_GROWTH])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[bears, lions], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.power(lions), Some(5));
    let s = settle(&s);
    assert_eq!(
        s.player(P1).life,
        18,
        "both triggers still deal their damage"
    );
}

/// Explosive Revelation (ruling): a library of only lands is revealed whole,
/// no damage is dealt, and the lands go back in an order you choose.
#[test]
fn explosive_revelation_with_only_lands_deals_nothing() {
    let s = Scenario::new()
        .hand(P0, &[EXPLOSIVE_REVELATION])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let t = settle(&resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    let t = match t.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&t, P0, cards),
        _ => t,
    };
    assert_eq!(t.player(P1).life, 20);
    assert_eq!(t.player(P0).library.len(), 3);
    assert_eq!(t.player(P0).hand.len(), 0);
}

/// Devastating Summons (ruling): sacrificing zero lands makes two 0/0
/// tokens, which die to the state-based check.
#[test]
fn devastating_summons_for_zero_makes_tokens_that_die() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[DEVASTATING_SUMMONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = settle(&resolve_top(
        &try_cast_x(&s, 0, Payment::from_pool()).unwrap(),
    ));
    assert!(t.permanents().all(|o| o.card.name != "Elemental Token"));
    assert!(t.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Advances to your next upkeep and returns the state with the rebound
/// offer (the card exiled by rebound) pending.
fn to_rebound_offer(t: &GameState) -> GameState {
    let turn = t.turn.number;
    let u = advance_until(t, |x| {
        x.turn.number > turn + 1
            && x.turn.active_player == P0
            && x.turn.step == Step::Upkeep
            && (x.pending.is_some() || !x.stack.is_empty())
    });
    settle(&u)
}

/// Soulsurge Elemental: first strike; its power is the number of creatures
/// you control (itself included, not theirs).
#[test]
fn soulsurge_elemental_counts_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULSURGE_ELEMENTAL, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let e = s.find_on_battlefield(P0, &SOULSURGE_ELEMENTAL).unwrap();
    assert_eq!((s.power(e), s.toughness(e)), (Some(3), Some(1)));
    assert!(s.has_keyword(e, Keyword::FirstStrike));
    let alone = Scenario::new()
        .battlefield(P0, &[SOULSURGE_ELEMENTAL])
        .build();
    let e = alone.find_on_battlefield(P0, &SOULSURGE_ELEMENTAL).unwrap();
    assert_eq!(alone.power(e), Some(1));
}

/// Spawning Breath: 1 damage to any target and an Eldrazi Spawn.
#[test]
fn spawning_breath_pings_and_makes_a_spawn() {
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[SPAWNING_BREATH, SPAWNING_BREATH])
        .mana(P0, ManaType::Red, 4)
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &SPAWNING_BREATH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 19);
    assert_eq!(spawn(&t, P0), 1);
    let t = resolve_top(&cast(
        &s,
        P0,
        &SPAWNING_BREATH,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert_eq!(spawn(&t, P0), 1);
}

/// Splinter Twin: the enchanted creature taps to make a hasty token copy,
/// exiled at the beginning of the next end step.
#[test]
fn splinter_twin_copies_the_creature_with_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SPLINTER_TWIN, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bears, "Create a token that's a copy");
    let t = settle(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    assert!(t.object(bears).unwrap().tapped);
    let copies: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Grizzly Bears" && o.id != bears)
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 1);
    let token = copies[0];
    assert!(t.object(token).unwrap().card.is_token);
    assert!(t.has_keyword(token, Keyword::Haste));
    assert_eq!((t.power(token), t.toughness(token)), (Some(2), Some(2)));
    // Exiled at the beginning of the next end step.
    let u = advance_until(&t, |x| x.turn.step == Step::End && x.priority.is_some());
    let u = settle(&u);
    assert!(
        u.permanents()
            .filter(|o| o.card.name == "Grizzly Bears")
            .count()
            == 1
    );
    assert!(u.find_on_battlefield(P0, &GRIZZLY_BEARS) == Some(bears));
}

/// Staggershock: 2 damage to any target, then rebound for 2 more.
#[test]
fn staggershock_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[STAGGERSHOCK])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &STAGGERSHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 18);
    assert_eq!(t.exile.len(), 1);
    let u = to_rebound_offer(&t);
    let u = match u.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => cast_from(&u, P0, card, vec![Target::Player(P1)], free()).unwrap(),
        other => panic!("expected a cast offer, got {other:?}"),
    };
    let u = settle(&u);
    assert_eq!(u.player(P1).life, 16);
    assert!(u.exile.is_empty());
}

/// Surreal Memoir: return an instant card at random from your graveyard
/// (only instants), and rebound.
#[test]
fn surreal_memoir_returns_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[SURREAL_MEMOIR])
        .graveyard(P0, &[LIGHTNING_BOLT, SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let t = resolve_top(&cast(&s, P0, &SURREAL_MEMOIR, vec![], Payment::from_pool()));
    let in_hand = |c: &OracleId| t.find_in_hand(P0, c).is_some();
    assert!(
        in_hand(&LIGHTNING_BOLT) != in_hand(&SHOCK),
        "exactly one instant"
    );
    assert!(!in_hand(&GRIZZLY_BEARS));
    assert_eq!(t.player(P0).hand.len(), 1);
    assert_eq!(t.exile.len(), 1);
    // Only one instant: that's the one.
    let one = Scenario::new()
        .hand(P0, &[SURREAL_MEMOIR])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let t = resolve_top(&cast(
        &one,
        P0,
        &SURREAL_MEMOIR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(t.find_in_hand(P0, &SHOCK).is_some());
}

/// Tuktuk the Explorer: haste; when it dies, Tuktuk the Returned, a
/// legendary 5/5 colorless Goblin Golem artifact creature token.
#[test]
fn tuktuk_the_explorer_returns_as_a_golem() {
    let s = Scenario::new()
        .battlefield(P0, &[TUKTUK_THE_EXPLORER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = s.find_on_battlefield(P0, &TUKTUK_THE_EXPLORER).unwrap();
    assert!(s.has_keyword(t, Keyword::Haste));
    let u = settle(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(t)],
        Payment::from_pool(),
    )));
    assert!(u.find_on_battlefield(P0, &TUKTUK_THE_EXPLORER).is_none());
    let returned = u
        .permanents()
        .find(|o| o.card.name == "Tuktuk the Returned")
        .expect("the token")
        .id;
    let c = u.characteristics(returned).unwrap();
    assert_eq!(
        (u.power(returned), u.toughness(returned)),
        (Some(5), Some(5))
    );
    assert!(c.colors.is_empty());
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Goblin") && c.has_subtype("Golem"));
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(u.object(returned).unwrap().card.is_token);
}

/// Valakut Fireboar: when it attacks, power and toughness switch until end
/// of turn.
#[test]
fn valakut_fireboar_switches_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VALAKUT_FIREBOAR])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let b = s.find_on_battlefield(P0, &VALAKUT_FIREBOAR).unwrap();
    assert_eq!((s.power(b), s.toughness(b)), (Some(1), Some(7)));
    let t = settle(&attack(&s, P0, &[b], P1));
    assert_eq!((t.power(b), t.toughness(b)), (Some(7), Some(1)));
    let turn = t.turn.number;
    let u = advance_until(&t, |x| x.turn.number > turn);
    assert_eq!((u.power(b), u.toughness(b)), (Some(1), Some(7)));
}

/// Vent Sentinel: defender; {1}{R}, {T}: damage to target player equal to the
/// number of creatures you control with defender.
#[test]
fn vent_sentinel_counts_defenders() {
    let s = Scenario::new()
        .battlefield(P0, &[VENT_SENTINEL, OGRE_SENTRY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let v = s.find_on_battlefield(P0, &VENT_SENTINEL).unwrap();
    assert!(s.has_keyword(v, Keyword::Defender));
    let i = ability_index(&s, v, "target player or planeswalker");
    let t =
        settle(&activate(&s, P0, v, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(t.player(P1).life, 18, "Sentinel and Ogre Sentry");
    assert!(t.object(v).unwrap().tapped);
}

// ----- Rulings -----------------------------------------------------------------

/// Soulsurge Elemental ruling: "its power is continuously calculated,
/// regardless of where it is": in the graveyard it counts the creatures
/// you control.
#[test]
fn soulsurge_elemental_counts_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SOULSURGE_ELEMENTAL])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let e = s.player(P0).graveyard[0];
    assert_eq!(s.power(e), Some(2));
}

/// Splinter Twin rulings: the creature's controller (not the Aura's)
/// activates it and gets the token; if the enchanted creature leaves before
/// the ability resolves, the token still copies it as it last existed.
#[test]
fn splinter_twin_copies_a_creature_that_left() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P1, &SPLINTER_TWIN, P0, &GRIZZLY_BEARS)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bears, "Create a token that's a copy");
    let t = activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap();
    // In response, the Bears die.
    let t = cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = settle(&t);
    assert!(t.object(bears).is_none_or(|o| o.zone != Zone::Battlefield));
    let token = t
        .permanents()
        .find(|o| o.card.name == "Grizzly Bears")
        .expect("the token copies the Bears as they last existed");
    assert_eq!(token.controller, P0, "the creature's controller gets it");
    assert!(token.card.is_token);
    assert!(t.has_keyword(token.id, Keyword::Haste));
}

/// Splinter Twin ruling: the token copies only what's printed: not the
/// counters on the creature, nor the ability Splinter Twin grants it.
#[test]
fn splinter_twin_token_copies_only_printed_values() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .attached(P0, &SPLINTER_TWIN, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bears, "Create a token that's a copy");
    let t = settle(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    let token = t
        .permanents()
        .find(|o| o.card.name == "Grizzly Bears" && o.id != bears)
        .unwrap()
        .id;
    assert_eq!((t.power(token), t.toughness(token)), (Some(2), Some(2)));
    assert!(
        !t.abilities_of(token).iter().any(|a| matches!(
            a,
            Ability::Activated(a) if a.text.as_deref().is_some_and(|x| x.contains("copy"))
        )),
        "Splinter Twin's granted ability isn't copied"
    );
}

/// Valakut Fireboar ruling: switching applies after every other effect,
/// whenever it began: a 1/7 switched, then given +3/+0, is 7/4, not 10/1.
#[test]
fn valakut_fireboar_switch_applies_after_later_pumps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VALAKUT_FIREBOAR])
        .hand(P0, &[REBELLIOUS_STRIKE])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let b = s.find_on_battlefield(P0, &VALAKUT_FIREBOAR).unwrap();
    let t = settle(&attack(&s, P0, &[b], P1));
    assert_eq!((t.power(b), t.toughness(b)), (Some(7), Some(1)));
    let t = settle(&cast(
        &t,
        P0,
        &REBELLIOUS_STRIKE,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(b), t.toughness(b)), (Some(7), Some(4)));
    assert!(t.find_on_battlefield(P0, &VALAKUT_FIREBOAR).is_some());
}

/// Traitorous Instinct ruling: it may target a creature you already
/// control; a tapped one untaps, gets +2/+0 and haste.
#[test]
fn traitorous_instinct_on_your_own_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TRAITOROUS_INSTINCT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = settle(&cast(
        &s,
        P0,
        &TRAITOROUS_INSTINCT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let o = t.object(bears).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert_eq!(t.power(bears), Some(4));
    assert!(t.has_keyword(bears, Keyword::Haste));
}

/// Staggershock (rebound) ruling: a spell with rebound that's countered
/// doesn't resolve, so it goes to the graveyard and won't be cast again.
#[test]
fn staggershock_countered_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[STAGGERSHOCK])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Blue, 3)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let t = cast(
        &s,
        P0,
        &STAGGERSHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&t, 0);
    let t = act(&t, GameAction::pass(P0));
    let t = settle(&cast(
        &t,
        P1,
        &CANCEL,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 20);
    assert!(t.find_in_graveyard(P0, &STAGGERSHOCK).is_some());
    assert!(t.exile.is_empty());
}

/// Tuktuk the Returned (rule 111.4): the token is defined legendary, a
/// copiable characteristic rather than an ability, so it stays legendary
/// after losing all abilities (Turn to Frog).
#[test]
fn tuktuk_the_returned_stays_legendary_without_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TUKTUK_THE_EXPLORER])
        .hand(P0, &[LIGHTNING_BOLT, TURN_TO_FROG])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let t = s.find_on_battlefield(P0, &TUKTUK_THE_EXPLORER).unwrap();
    let u = settle(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(t)],
        Payment::from_pool(),
    )));
    let returned = u
        .permanents()
        .find(|o| o.card.name == "Tuktuk the Returned")
        .expect("the token")
        .id;
    assert!(
        u.object(returned).unwrap().card.is_legendary(),
        "in its definition"
    );
    let v = settle(&resolve_top(&cast(
        &u,
        P0,
        &TURN_TO_FROG,
        vec![Target::Object(returned)],
        Payment::from_pool(),
    )));
    let c = v.characteristics(returned).unwrap();
    assert!(c.has_subtype("Frog"), "Turn to Frog applied");
    assert!(c.supertypes.contains(&Supertype::Legendary));
}
