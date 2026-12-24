//! Behaviour tests for the green Coldsnap (CSP) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn activated_index(s: &GameState, id: ObjectId) -> usize {
    s.object(id)
        .unwrap()
        .card
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap()
}

/// Rimehorn Aurochs: "{2}{S}: Target creature blocks target creature this
/// turn if able" (rule 509.1c): the first target must block the second
/// when it attacks; blocking nothing is refused. "Whenever this creature
/// attacks, it gets +1/+0 until end of turn for each other attacking
/// Aurochs."
#[test]
fn rimehorn_aurochs_forces_a_block_and_grows_with_other_aurochs() {
    let s = Scenario::new()
        .battlefield(P0, &[RIMEHORN_AUROCHS, RIMEHORN_AUROCHS])
        .battlefield(P0, &[SNOW_COVERED_FOREST; 3])
        .battlefield(P1, &[GIANT_SPIDER])
        .build();
    let aurochs = s.find_all_on_battlefield(P0, &RIMEHORN_AUROCHS);
    let lands = s.find_all_on_battlefield(P0, &SNOW_COVERED_FOREST);
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let i = activated_index(&s, aurochs[0]);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            aurochs[0],
            i,
            vec![Target::Object(spider), Target::Object(aurochs[0])],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    let s = attack(&to_declare_attackers(&s), P0, &aurochs, P1);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(aurochs[0]), Some(4));
    assert_eq!(s.power(aurochs[1]), Some(4));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(spider, aurochs[1])]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(spider, aurochs[0])]).is_ok());
}

/// P0's `card` on the battlefield in turn 1's main phase with `age` age
/// counters, played to turn 3's upkeep with its triggers on the stack.
fn at_upkeep(
    card: &OracleId,
    age: u32,
    setup: impl Fn(Scenario) -> Scenario,
) -> (GameState, ObjectId) {
    let s = setup(
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(card))
            .step(Step::PrecombatMain)
            .unknown_library(P1, 10),
    );
    let s = if age > 0 {
        s.counters(P0, card, CounterKind::age(), age)
    } else {
        s
    }
    .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    (s, id)
}

/// Hibernation's End: "Whenever you pay this enchantment's cumulative
/// upkeep, you may search your library for a creature card with mana
/// value equal to the number of age counters on this enchantment, put it
/// onto the battlefield, then shuffle." Ruling: exactly that mana value.
#[test]
fn hibernations_end_finds_a_creature_of_its_age() {
    let (s, _) = at_upkeep(&HIBERNATIONS_END, 1, |s| {
        s.library(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS, GRIZZLY_BEARS])
    });
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Two age counters: the Bears (mana value 2) can be found, the Elves
    // can't.
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    assert!(act_err(&s, P0, elves));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

fn act_err(s: &GameState, player: PlayerId, card: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseObjects {
            player,
            objects: vec![card],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Sheltering Ancient: "Cumulative upkeep—Put a +1/+1 counter on a
/// creature an opponent controls." Rulings: the same creature may get
/// every counter; with no creature an opponent controls it can't be paid
/// and is sacrificed.
#[test]
fn sheltering_ancient_feeds_an_opponents_creature() {
    let (s, id) = at_upkeep(&SHELTERING_ANCIENT, 1, |s| {
        s.battlefield(P1, &[GRIZZLY_BEARS])
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    // The Bears, the only creature P1 controls, gets both counters.
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.power(bears), Some(4));

    let (s, id) = at_upkeep(&SHELTERING_ANCIENT, 0, |s| s);
    let s = resolve_top(&s);
    assert!(
        s.object(id).is_none(),
        "no creature to pay with: sacrificed"
    );
}

/// Arctic Nishoba: "When this creature dies, you gain 2 life for each age
/// counter on it." Not paying with two counters: 4 life.
#[test]
fn arctic_nishoba_gains_life_for_its_age_counters() {
    let (s, id) = at_upkeep(&ARCTIC_NISHOBA, 1, |s| s);
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.object(id).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Freyalise's Radiance: "Snow permanents don't untap during their
/// controllers' untap steps."
#[test]
fn freyalises_radiance_keeps_snow_permanents_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[FREYALISES_RADIANCE])
        .battlefield_tapped(P1, &[SNOW_COVERED_FOREST, FOREST])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let snow = s.find_on_battlefield(P1, &SNOW_COVERED_FOREST).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(snow).unwrap().tapped);
    assert!(!s.object(forest).unwrap().tapped);
}

/// Ronom Hulk: "Protection from snow": a snow creature can't block it,
/// a nonsnow one can.
#[test]
fn ronom_hulk_has_protection_from_snow() {
    let snow_bear = CardDefinition::creature(
        OracleId::new("test-snow-bear"),
        "Test Snow Bear",
        "{1}{G}",
        &["Bear"],
        2,
        2,
    )
    .with_supertype(Supertype::Snow);
    let s = Scenario::new()
        .battlefield(P0, &[RONOM_HULK])
        .permanent(P1, snow_bear)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let hulk = s.find_on_battlefield(P0, &RONOM_HULK).unwrap();
    let snow = s.find_on_battlefield_named(P1, "Test Snow Bear").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[hulk], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(snow, hulk)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, hulk)]).is_ok());
}

/// Shape of the Wiitigo: "When this Aura enters, put six +1/+1 counters
/// on enchanted creature. At the beginning of your upkeep, put a +1/+1
/// counter on enchanted creature if it attacked or blocked since your
/// last upkeep. Otherwise, remove a +1/+1 counter from it."
#[test]
fn shape_of_the_wiitigo_grows_while_its_creature_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHAPE_OF_THE_WIITIGO])
        .mana(P0, ManaType::Green, 6)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHAPE_OF_THE_WIITIGO,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(bears), Some(8));
    // It didn't attack or block before turn 3's upkeep: one comes off.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(7));
    // It attacks in turn 3: turn 5's upkeep puts one on.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(8));
}

/// Allosaurus Rider: "You may exile two green cards from your hand rather than
/// pay this spell's mana cost. Its power and toughness are each equal to 1
/// plus the number of lands you control."
#[test]
fn allosaurus_rider_grows_with_lands_and_can_be_pitched() {
    let s = Scenario::new()
        .battlefield(P0, &[ALLOSAURUS_RIDER, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let rider = s.find_on_battlefield(P0, &ALLOSAURUS_RIDER).unwrap();
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(4), Some(4)));

    let s = Scenario::new()
        .hand(P0, &[ALLOSAURUS_RIDER, GRIZZLY_BEARS, GIANT_SPIDER, SHOCK])
        .build();
    let rider = s.find_in_hand(P0, &ALLOSAURUS_RIDER).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let spider = s.find_in_hand(P0, &GIANT_SPIDER).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let pay = |cards: Vec<ObjectId>| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: cards.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, rider, vec![], pay(vec![bears, shock])).is_err());
    let s = resolve_top(&cast_from(&s, P0, rider, vec![], pay(vec![bears, spider])).unwrap());
    let rider = s.find_on_battlefield(P0, &ALLOSAURUS_RIDER).unwrap();
    assert_eq!(s.power(rider), Some(1), "no lands: 1/1");
}

/// Aurochs Herd: "Trample. When this creature enters, you may search your
/// library for an Aurochs card, reveal it, put it into your hand, then
/// shuffle. Whenever this creature attacks, it gets +1/+0 until end of turn
/// for each other attacking Aurochs."
#[test]
fn aurochs_herd_searches_for_an_aurochs_and_grows_with_others() {
    let s = Scenario::new()
        .hand(P0, &[AUROCHS_HERD])
        .library(P0, &[FOREST, AUROCHS, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let aurochs = find_in_library(&s, P0, &AUROCHS).unwrap();
    let s = resolve_top(&cast(&s, P0, &AUROCHS_HERD, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![aurochs]);
    assert!(s.find_in_hand(P0, &AUROCHS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[AUROCHS_HERD, AUROCHS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let herd = s.find_on_battlefield(P0, &AUROCHS_HERD).unwrap();
    let other = s.find_on_battlefield(P0, &AUROCHS).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[herd, other], P1);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(herd), Some(5), "one other attacking Aurochs");
    assert_eq!(s.power(other), Some(3));
}

/// Boreal Centaur: "{S}: This creature gets +1/+1 until end of turn. Activate
/// only once each turn."
#[test]
fn boreal_centaur_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BOREAL_CENTAUR, SNOW_COVERED_FOREST, SNOW_COVERED_FOREST],
        )
        .build();
    let centaur = s.find_on_battlefield(P0, &BOREAL_CENTAUR).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Snow-Covered Forest")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&activate(&s, P0, centaur, 0, vec![], Payment::tap(&[lands[0]])).unwrap());
    assert_eq!((s.power(centaur), s.toughness(centaur)), (Some(3), Some(3)));
    assert!(
        activate(&s, P0, centaur, 0, vec![], Payment::tap(&[lands[1]])).is_err(),
        "only once each turn"
    );
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack: a "may" is accepted, a discard takes the first cards.
fn resolve(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { count, .. },
                ..
            }) => {
                let hand: Vec<ObjectId> =
                    s.player(player).hand.iter().take(count).copied().collect();
                choose(&s, player, hand)
            }
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Boreal Druid: "{T}: Add {C}."
#[test]
fn boreal_druid_taps_for_colorless() {
    let s = Scenario::new().battlefield(P0, &[BOREAL_DRUID]).build();
    let druid = on_battlefield(&s, P0, &BOREAL_DRUID);
    let s = activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Brooding Saurian: "At the beginning of each end step, each player gains
/// control of all nontoken permanents they own."
#[test]
fn brooding_saurian_returns_stolen_permanents_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[BROODING_SAURIAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ACT_OF_TREASON])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACT_OF_TREASON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "stolen for the turn"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "back with its owner"
    );
}

/// Bull Aurochs: "Whenever this creature attacks, it gets +1/+0 until end of
/// turn for each other attacking Aurochs."
#[test]
fn bull_aurochs_grows_with_other_attacking_aurochs() {
    let s = Scenario::new()
        .battlefield(P0, &[BULL_AUROCHS, AUROCHS, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bull = on_battlefield(&s, P0, &BULL_AUROCHS);
    let other = on_battlefield(&s, P0, &AUROCHS);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bull, other, bears], P1);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        s.power(bull),
        Some(3),
        "one other attacking Aurochs; Bears isn't one"
    );
    assert!(s.has_keyword(bull, Keyword::Trample));
}

/// Frostweb Spider: "Whenever this creature blocks a creature with flying,
/// put a +1/+1 counter on this creature at end of combat."
#[test]
fn frostweb_spider_grows_after_blocking_a_flier() {
    for (attacker, counters) in [(ORNITHOPTER, 1u32), (GRIZZLY_BEARS, 0)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[FROSTWEB_SPIDER])
            .battlefield(P1, std::slice::from_ref(&attacker))
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let spider = on_battlefield(&s, P0, &FROSTWEB_SPIDER);
        let atk = on_battlefield(&s, P1, &attacker);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P1, &[atk], P0);
        let s = to_declare_blockers(&s);
        let s = act(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: spider,
                    attacker: atk,
                }],
            )
            .build(),
        );
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        let s = resolve(&s);
        let n = s
            .object(spider)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied()
            .unwrap_or(0);
        assert_eq!(n, counters);
    }
}

/// Martyr of Spores: "{1}, Reveal X green cards from your hand, Sacrifice this
/// creature: Target creature gets +X/+X until end of turn."
#[test]
fn martyr_of_spores_pumps_by_the_cards_revealed() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTYR_OF_SPORES, HILL_GIANT])
        .hand(P0, &[GIANT_SPIDER, GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let martyr = on_battlefield(&s, P0, &MARTYR_OF_SPORES);
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let spider = s.find_in_hand(P0, &GIANT_SPIDER).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let reveal = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Reveal).collect(),
        ..Payment::from_pool()
    };
    let i = ability_index(&s, martyr, "Reveal X green");
    assert!(
        activate_x(
            &s,
            P0,
            martyr,
            i,
            vec![Target::Object(giant)],
            reveal(vec![spider, shock]),
            2
        )
        .is_err(),
        "Shock isn't green"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            martyr,
            i,
            vec![Target::Object(giant)],
            reveal(vec![spider, bears]),
            2,
        )
        .unwrap(),
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
}

/// Mystic Melting: "Destroy target artifact or enchantment. Draw a card at the
/// beginning of the next turn's upkeep."
#[test]
fn mystic_melting_destroys_and_draws_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[SEAL_OF_FIRE, GRIZZLY_BEARS])
        .hand(P0, &[MYSTIC_MELTING])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::Green, 4)
        .build();
    let seal = on_battlefield(&s, P1, &SEAL_OF_FIRE);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &MYSTIC_MELTING,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTIC_MELTING,
        vec![Target::Object(seal)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SEAL_OF_FIRE).is_some());
    let before = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).hand.len(), before + 1);
}

/// Ohran Viper: combat damage to a creature destroys it at end of combat;
/// combat damage to a player lets you draw.
#[test]
fn ohran_viper_destroys_creatures_and_draws_off_players() {
    let s = Scenario::new()
        .battlefield(P0, &[OHRAN_VIPER])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let viper = on_battlefield(&s, P0, &OHRAN_VIPER);
    let angel = on_battlefield(&s, P1, &SERRA_ANGEL);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[viper], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: viper,
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = resolve(&s);
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "destroyed at end of combat"
    );

    let s = Scenario::new()
        .battlefield(P0, &[OHRAN_VIPER])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let viper = on_battlefield(&s, P0, &OHRAN_VIPER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[viper], P1);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Simian Brawler: "Discard a land card: This creature gets +1/+1 until end
/// of turn."
#[test]
fn simian_brawler_discards_lands_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[SIMIAN_BRAWLER])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let brawler = on_battlefield(&s, P0, &SIMIAN_BRAWLER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Discard(c)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, brawler, 0, vec![], pay(bears)).is_err(),
        "not a land"
    );
    let s = resolve_top(&activate(&s, P0, brawler, 0, vec![], pay(forest)).unwrap());
    assert_eq!((s.power(brawler), s.toughness(brawler)), (Some(4), Some(4)));
}

/// Sound the Call: the Wolf token gets +1/+1 for each Sound the Call in each
/// graveyard.
#[test]
fn sound_the_call_wolf_grows_with_graveyard_copies() {
    let s = Scenario::new()
        .hand(P0, &[SOUND_THE_CALL])
        .graveyard(P0, &[SOUND_THE_CALL])
        .graveyard(P1, &[SOUND_THE_CALL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SOUND_THE_CALL, vec![], Payment::from_pool()));
    let wolf = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Wolf Token")
        .expect("a Wolf")
        .id;
    // Two in graveyards, and the resolved spell is now a third.
    assert_eq!((s.power(wolf), s.toughness(wolf)), (Some(4), Some(4)));
}

/// Steam Spitter: "Reach. {R}: This creature gets +1/+0 until end of turn."
#[test]
fn steam_spitter_pumps_for_red() {
    let s = Scenario::new()
        .battlefield(P0, &[STEAM_SPITTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let spitter = on_battlefield(&s, P0, &STEAM_SPITTER);
    assert!(s.has_keyword(spitter, Keyword::Reach));
    let i = ability_index(&s, spitter, "+1/+0");
    let s = resolve_top(&activate(&s, P0, spitter, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, spitter, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(spitter), Some(3));
}

/// Cast before the search finds anything; the search then goes on without
/// it, and the Wurm resolves after. An opponent's library doesn't count.
#[test]
fn panglacial_wurm_is_cast_while_searching() {
    let s = Scenario::new()
        .hand(P0, &[RAMPANT_GROWTH])
        .library(P0, &[PANGLACIAL_WURM, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = play(&s, P0, &RAMPANT_GROWTH, vec![]);
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(cards.len(), 1);
    let s = cast_from(&s, P0, cards[0], vec![], Payment::from_pool()).unwrap();
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bf(&s, P0, &PANGLACIAL_WURM)), (9, 5));
}
