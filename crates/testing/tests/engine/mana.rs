//! Mana (rule 106): Treasure, hybrid mana, lands with a choice of color,
//! mana with spending restrictions and riders, and mana that doesn't empty.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mana::{ManaRestriction, ManaRider};
use mtg_engine::*;

#[test]
fn treasure_pays_for_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[RAPACIOUS_DRAGON, BEAR_CUB])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RAPACIOUS_DRAGON,
        vec![],
        Payment::tap(&mountains),
    )));
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(treasures.len(), 2);
    // Bear Cub ({1}{G}) paid with two Treasures, one chosen as green.
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(treasures[0], 0, Some(ManaType::Green)),
            ManaSource::new(treasures[1], 0, Some(ManaType::Red)),
        ],
        ..Payment::default()
    };
    let s = cast_from(&s, P0, bear, vec![], payment).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert!(
        s.object(treasures[0]).is_none(),
        "sacrificed and gone (704.5d)"
    );
}

#[test]
fn hybrid_mana_and_exile_instead_of_graveyard() {
    // {G/W} is payable with either color (rule 107.4e).
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, FOREST, ISLAND])
        .hand(P0, &[DRYAD_MILITANT])
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(try_cast(&s, P0, &DRYAD_MILITANT, vec![], Payment::tap(&[island])).is_err());
    assert!(try_cast(&s, P0, &DRYAD_MILITANT, vec![], Payment::tap(&[plains])).is_ok());
    assert!(try_cast(&s, P0, &DRYAD_MILITANT, vec![], Payment::tap(&[forest])).is_ok());
    // Wilt-Leaf Liege: one Forest and three Plains pay {1}{G/W}{G/W}{G/W}.
    let s2 = Scenario::new()
        .battlefield(P0, &[FOREST, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[WILT_LEAF_LIEGE])
        .build();
    let lands: Vec<ObjectId> = s2.permanents().map(|o| o.id).collect();
    assert_eq!(
        cast(&s2, P0, &WILT_LEAF_LIEGE, vec![], Payment::tap(&lands))
            .stack
            .len(),
        1
    );
    // Dryad Militant: an instant would go to the graveyard; it's exiled instead.
    let s = Scenario::new()
        .battlefield(P0, &[DRYAD_MILITANT, MOUNTAIN])
        .hand(P0, &[BURST_LIGHTNING])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &BURST_LIGHTNING).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(BURST_LIGHTNING))
    );
}

#[test]
fn gain_land_enters_tapped_triggers_and_taps_for_either_color() {
    let s = Scenario::new().hand(P0, &[BLOODFELL_CAVES]).build();
    let land = s.find_in_hand(P0, &BLOODFELL_CAVES).unwrap();
    let s = apply(
        &s,
        GameAction::play_land(P0, land).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let land = s.find_on_battlefield(P0, &BLOODFELL_CAVES).unwrap();
    assert!(
        s.object(land).unwrap().tapped,
        "enters tapped (rule 614.1c)"
    );
    assert_eq!(s.stack.len(), 1, "the enters trigger is on the stack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);

    // Untap it (next turn would) and tap for either color.
    let s = Scenario::new().battlefield(P0, &[BLOODFELL_CAVES]).build();
    let land = s.find_on_battlefield(P0, &BLOODFELL_CAVES).unwrap();
    let tap = |choice: Option<ManaType>| {
        GameAction::activate(P0, land, 2)
            .mana_choice(choice)
            .build()
    };
    let next = apply(&s, tap(Some(ManaType::Red)), &ApplyFlags::NONE).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Red), 1);
    let next = apply(&s, tap(Some(ManaType::Black)), &ApplyFlags::NONE).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Black), 1);
    assert!(matches!(
        apply(&s, tap(None), &ApplyFlags::NONE).unwrap_err(),
        InvalidAction::InvalidChoice { .. }
    ));
    assert!(matches!(
        apply(&s, tap(Some(ManaType::Green)), &ApplyFlags::NONE).unwrap_err(),
        InvalidAction::InvalidChoice { .. }
    ));

    // As a mana source inside a payment, the choice rides along.
    let s = Scenario::new()
        .battlefield(P0, &[BLOODFELL_CAVES, SWAMP])
        .hand(P0, &[HIGHBORN_VAMPIRE])
        .build();
    let caves = s.find_on_battlefield(P0, &BLOODFELL_CAVES).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let vampire = s.find_in_hand(P0, &HIGHBORN_VAMPIRE).unwrap();
    // {3}{B} needs four mana; two lands can't do it.
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(caves, 2, Some(ManaType::Black)),
            ManaSource::new(swamp, 0, None),
        ],
        ..Payment::default()
    };
    let err = apply(
        &s,
        GameAction::cast(P0, vampire).payment(payment).build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }));
}

#[test]
fn giada_counters_and_angel_only_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[GIADA_FONT_OF_HOPE, SERRA_ANGEL, PLAINS, PLAINS])
        .hand(P0, &[DAZZLING_ANGEL, SAVANNAH_LIONS])
        .build();
    let giada = s.find_on_battlefield(P0, &GIADA_FONT_OF_HOPE).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    // Giada's mana pays for an Angel spell...
    let mut payment = Payment::tap(&plains);
    payment.mana_sources.push(ManaSource::new(giada, 3, None));
    let s = resolve_top(&cast(&s, P0, &DAZZLING_ANGEL, vec![], payment.clone()));
    let dazzling = s.find_on_battlefield(P0, &DAZZLING_ANGEL).unwrap();
    // ...and the Angel entered with a counter per Angel already controlled.
    assert_eq!(
        s.object(dazzling)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    // Restricted mana can't pay for a non-Angel.
    let s = Scenario::new()
        .battlefield(P0, &[GIADA_FONT_OF_HOPE])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let giada = s.find_on_battlefield(P0, &GIADA_FONT_OF_HOPE).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(giada, 3, None)],
        ..Payment::default()
    };
    assert!(matches!(
        cast_from(&s, P0, lions, vec![], payment),
        Err(InvalidAction::CannotPayCost { .. })
    ));
}

#[test]
fn secluded_courtyard_mana_is_restricted_to_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[SECLUDED_COURTYARD, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[FOREST])
        .build();
    let land = s.find_in_hand(P0, &SECLUDED_COURTYARD).unwrap();
    let s = apply(
        &s,
        GameAction::play_land(P0, land).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let courtyard = enter_choice_for(&s, &SECLUDED_COURTYARD);
    let s = name(&s, P0, "Bear");
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mana_from = |color: ManaType| Payment {
        mana_sources: vec![
            ManaSource::new(courtyard, 2, Some(color)),
            ManaSource::new(forest, 0, None),
        ],
        ..Payment::default()
    };
    // A Cat can't use it.
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(matches!(
        cast_from(&s, P0, lions, vec![], mana_from(ManaType::White)),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    // A Bear can.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], mana_from(ManaType::Green)));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn savage_ventmaw_mana_persists_until_end_of_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVAGE_VENTMAW])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let ventmaw = s.find_on_battlefield(P0, &SAVAGE_VENTMAW).unwrap();
    let s = resolve_top(&attack(&s, P0, &[ventmaw], P1));
    assert_eq!(s.player(P0).mana_pool.total(), 6);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert_eq!(s.player(P0).mana_pool.total(), 6, "kept through the steps");
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0, "gone with the turn");
}

#[test]
fn pyromancers_goggles_copy_red_spells_paid_with_their_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCERS_GOGGLES])
        .hand(P0, &[BURST_LIGHTNING])
        .build();
    let goggles = s.find_on_battlefield(P0, &PYROMANCERS_GOGGLES).unwrap();
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&[goggles]),
    );
    assert_eq!(s.stack.len(), 2, "spell + the Goggles' trigger");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn carnelian_orb_gives_dragons_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[CARNELIAN_ORB_OF_DRAGONKIND])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[SHIVAN_DRAGON])
        .build();
    let orb = s
        .find_on_battlefield(P0, &CARNELIAN_ORB_OF_DRAGONKIND)
        .unwrap();
    let mut sources = s.find_all_on_battlefield(P0, &MOUNTAIN);
    sources.push(orb);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIVAN_DRAGON,
        vec![],
        Payment::tap(&sources),
    ));
    let dragon = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    assert!(s.has_keyword(dragon, Keyword::Haste));
}

#[test]
fn generic_is_paid_with_mana_not_needed_for_the_next_spell() {
    // {B}{B}{R} floating: Fake Your Own Death ({1}{B}) spends the red on its
    // generic part, so Deathmark ({B}) can still be cast.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FAKE_YOUR_OWN_DEATH, DEATHMARK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAKE_YOUR_OWN_DEATH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEATHMARK,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn player_chooses_which_pool_mana_pays() {
    // Rules 106.4 / 601.2g-h: with {B}{B}{R} floating, the player decides
    // which mana pays Hungry Ghoul's {1}{B}. Left to the engine, the {1} is
    // paid with black (colorless first, then WUBRG order); the player may
    // spend the red instead.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[HUNGRY_GHOUL])
        .build();
    let auto = cast(&s, P0, &HUNGRY_GHOUL, vec![], Payment::from_pool());
    assert_eq!(auto.player(P0).mana_pool.get(ManaType::Red), 1);
    let chosen = cast(
        &s,
        P0,
        &HUNGRY_GHOUL,
        vec![],
        Payment::from_pool().with_pool(vec![0, 2]),
    );
    assert_eq!(chosen.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(chosen.player(P0).mana_pool.get(ManaType::Red), 0);
    // A choice that can't pay the cost exactly is refused, state untouched.
    for bad in [vec![2, 2], vec![0], vec![0, 1, 2], vec![2, 7]] {
        assert!(
            try_cast(
                &s,
                P0,
                &HUNGRY_GHOUL,
                vec![],
                Payment::from_pool().with_pool(bad.clone())
            )
            .is_err(),
            "{bad:?}"
        );
    }
    let s2 = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[HUNGRY_GHOUL])
        .build();
    assert!(
        try_cast(
            &s2,
            P0,
            &HUNGRY_GHOUL,
            vec![],
            Payment::from_pool().with_pool(vec![0, 1])
        )
        .is_err(),
        "no black among the chosen mana"
    );
}

#[test]
fn chosen_pool_mana_includes_mana_from_the_payments_sources() {
    // The payment's mana abilities add their mana after what's floating, so
    // floating mana keeps its position: {R} is unit 0, the Swamp's {B} unit 1.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[HUNGRY_GHOUL])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    // Pay with the Swamp's black and the floating red, keeping the floating
    // black.
    let after = cast(
        &s,
        P0,
        &HUNGRY_GHOUL,
        vec![],
        Payment::tap(&[swamp]).with_pool(vec![0, 2]),
    );
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(after.player(P0).mana_pool.total(), 1);
}

// Mana costs and the mana pool on their own.

#[test]
fn parses_costs() {
    let c = ManaCost::parse("{2}{G}{G}").unwrap();
    assert_eq!(c.mana_value(), 4);
    assert_eq!(c.colors(), vec![Color::Green]);
    assert_eq!(c.to_string(), "{2}{G}{G}");
    assert_eq!(ManaCost::parse("").unwrap().mana_value(), 0);
    assert_eq!(ManaCost::parse("{0}").unwrap().symbols.len(), 0);
    assert_eq!(ManaCost::parse("{X}{U}{U}").unwrap().x_count(), 1);
    assert!(ManaCost::parse("{Q}").is_err());
    let p = ManaCost::parse("{1}{G/P}").unwrap();
    assert_eq!(p.to_string(), "{1}{G/P}");
    assert_eq!(p.mana_value(), 2);
    assert_eq!(p.colors(), vec![Color::Green]);
    assert_eq!(p.phyrexian_count(), 1);
    assert_eq!(p.without_symbols(&p.life_symbols(&[])).to_string(), "{1}");
    assert!(ManaCost::parse("2G").is_err());
    // Rules 107.4e / 202.3f: {2/W} counts 2 and is white.
    let m = ManaCost::parse("{2/W}{2/U}").unwrap();
    assert_eq!(m.to_string(), "{2/W}{2/U}");
    assert_eq!(m.mana_value(), 4);
    assert_eq!(m.colors(), vec![Color::White, Color::Blue]);
}

#[test]
fn pays_monocolored_hybrid_with_its_color_or_two_generic() {
    let cost = ManaCost::parse("{2/W}").unwrap();
    let mut pool = ManaPool::default();
    pool.add(ManaType::White, 1);
    pool.pay(&cost, 0).unwrap();
    assert_eq!(pool.get(ManaType::White), 0);
    let mut pool = ManaPool::default();
    pool.add(ManaType::Red, 2);
    pool.pay(&cost, 0).unwrap();
    assert_eq!(pool.get(ManaType::Red), 0);
    let mut pool = ManaPool::default();
    pool.add(ManaType::Red, 1);
    assert!(pool.pay(&cost, 0).is_err());
}

#[test]
fn pays_generic_with_colorless_first() {
    let mut pool = ManaPool::default();
    pool.add(ManaType::Green, 2);
    pool.add(ManaType::Colorless, 1);
    pool.pay(&ManaCost::parse("{1}{G}").unwrap(), 0).unwrap();
    assert_eq!(pool.get(ManaType::Green), 1);
    assert_eq!(pool.get(ManaType::Colorless), 0);
}

#[test]
fn generic_keeps_mana_still_needed() {
    let mut pool = ManaPool::default();
    pool.add(ManaType::Black, 2);
    pool.add(ManaType::Red, 1);
    let keep = [vec![true, true, false]];
    let all = [true; 3];
    let cost = ManaCost::parse("{1}{B}").unwrap();
    pool.pay_keeping(&cost, 0, &all, &[], &keep).unwrap();
    assert_eq!(pool.get(ManaType::Black), 1, "the red paid the {{1}}");
    // With nothing to keep, the generic part may take either.
    let mut pool = ManaPool::default();
    pool.add(ManaType::Black, 2);
    pool.add(ManaType::Red, 1);
    pool.pay(&cost, 0).unwrap();
    assert_eq!(pool.total(), 1);
}

#[test]
fn refuses_short_payment_without_changing_pool() {
    let mut pool = ManaPool::default();
    pool.add(ManaType::Red, 2);
    let before = pool.clone();
    assert!(pool.pay(&ManaCost::parse("{1}{G}").unwrap(), 0).is_err());
    assert_eq!(pool, before);
    assert!(pool.pay(&ManaCost::parse("{X}{R}").unwrap(), 2).is_err());
    assert!(pool.pay(&ManaCost::parse("{X}{R}").unwrap(), 1).is_ok());
    assert!(pool.is_empty());
}

// ----- Hybrid Phyrexian mana (rule 107.4f) -----------------------------------

/// Rule 107.4e: either half pays a hybrid symbol, so what's missing is
/// said of the symbols, not of one half; what the rest of the cost lacks
/// comes first.
#[test]
fn a_hybrid_shortfall_names_the_symbols() {
    let short = |cost: &str, pool: &mut ManaPool| {
        pool.pay(&ManaCost::parse(cost).unwrap(), 0)
            .unwrap_err()
            .to_string()
    };
    let mut pool = ManaPool::default();
    assert_eq!(
        short("{C/W}{C/U}", &mut pool),
        "need more mana for {C/W}{C/U}"
    );
    assert_eq!(short("{2/W}", &mut pool), "need more mana for {2/W}");
    assert_eq!(short("{R}{R/W}", &mut pool), "need 1 more red mana");
    pool.add(ManaType::Red, 1);
    assert_eq!(short("{R}{R/W}", &mut pool), "need more mana for {R/W}");
    assert_eq!(short("{R}{G}", &mut pool), "need 1 more green mana");
}

/// A sorcery costing {1}{R/G/P}: the {R/G/P} is payable with {R}, {G} or 2
/// life.
fn hybrid_phyrexian_spell() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-rgp"), "Ruinous Gift", "{1}{R/G/P}")
        .spell(vec![], Effect::Sequence(vec![]))
}

#[test]
fn parses_hybrid_phyrexian_symbols() {
    let c = ManaCost::parse("{2}{R}{R/G/P}{G}").unwrap();
    assert_eq!(c.to_string(), "{2}{R}{R/G/P}{G}");
    // Rule 202.3g: each Phyrexian symbol contributes 1.
    assert_eq!(c.mana_value(), 5);
    // Rule 107.4f: it is both of its component colors.
    assert_eq!(c.colors(), vec![Color::Red, Color::Green]);
    let rw = ManaCost::parse("{R/W/P}").unwrap();
    assert_eq!(rw.colors(), vec![Color::White, Color::Red]);
    assert!(rw.symbols[0].is_of_color(Color::White));
    assert!(rw.symbols[0].is_of_color(Color::Red));
    assert!(!rw.symbols[0].is_of_color(Color::Green));
    // Payable with 2 life like any Phyrexian symbol.
    assert_eq!(c.phyrexian_count(), 1);
    assert_eq!(
        c.without_symbols(&c.life_symbols(&[])).to_string(),
        "{2}{R}{G}"
    );
    assert!(ManaCost::parse("{R/R/P}").is_err());
    assert!(ManaCost::parse("{R/G/B/P}").is_err());
}

#[test]
fn pays_hybrid_phyrexian_with_either_color() {
    let cost = ManaCost::parse("{R/G/P}").unwrap();
    for kind in [ManaType::Red, ManaType::Green] {
        let mut pool = ManaPool::default();
        pool.add(kind, 1);
        pool.pay(&cost, 0).unwrap();
        assert!(pool.is_empty());
    }
    let mut pool = ManaPool::default();
    pool.add(ManaType::White, 1);
    assert!(pool.pay(&cost, 0).is_err());
}

#[test]
fn a_hybrid_phyrexian_cost_is_paid_with_either_color_or_two_life() {
    let card = OracleId::new("test-rgp");
    for kind in [ManaType::Red, ManaType::Green] {
        let with_mana = Scenario::new()
            .card_in_hand(P0, hybrid_phyrexian_spell())
            .mana(P0, kind, 2)
            .build();
        let next = try_cast(&with_mana, P0, &card, vec![], Payment::from_pool()).unwrap();
        assert_eq!(next.stack.len(), 1);
        assert_eq!(next.player(P0).life, 20);
    }
    let with_life = Scenario::new()
        .card_in_hand(P0, hybrid_phyrexian_spell())
        .mana(P0, ManaType::White, 1)
        .build();
    let paid = Payment {
        phyrexian_life: 1,
        ..Payment::from_pool()
    };
    let next = try_cast(&with_life, P0, &card, vec![], paid).unwrap();
    assert_eq!(next.stack.len(), 1);
    assert_eq!(
        next.player(P0).life,
        18,
        "rule 107.4f: 2 life for {{R/G/P}}"
    );
    // Neither of its colors nor life: it can't be paid.
    let white = Scenario::new()
        .card_in_hand(P0, hybrid_phyrexian_spell())
        .mana(P0, ManaType::White, 2)
        .build();
    assert!(try_cast(&white, P0, &card, vec![], Payment::from_pool()).is_err());
}

/// Rules 107.4f / 702.51a: a Phyrexian symbol not paid with life is paid
/// with mana of its color, which a convoking creature of that color may
/// pay; a hybrid Phyrexian one with either color.
#[test]
fn convoke_pays_phyrexian_and_hybrid_phyrexian_symbols() {
    let spell = CardDefinition::sorcery(
        OracleId::new("test-convoke-p"),
        "Gathered Gift",
        "{G/P}{R/W/P}",
    )
    .with_keywords(&[Keyword::Convoke])
    .spell(vec![], Effect::Sequence(vec![]));
    let green =
        CardDefinition::creature(OracleId::new("test-green"), "Green One", "{G}", &[], 1, 1);
    let white =
        CardDefinition::creature(OracleId::new("test-white"), "White One", "{W}", &[], 1, 1);
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .permanent(P0, green)
        .permanent(P0, white)
        .build();
    let tapped = vec![
        s.find_on_battlefield(P0, &OracleId::new("test-green"))
            .unwrap(),
        s.find_on_battlefield(P0, &OracleId::new("test-white"))
            .unwrap(),
    ];
    let paid = Payment {
        additional: vec![AdditionalCost::Convoke(tapped)],
        ..Payment::from_pool()
    };
    let next = try_cast(&s, P0, &OracleId::new("test-convoke-p"), vec![], paid).unwrap();
    assert_eq!(next.stack.len(), 1);
    assert_eq!(next.player(P0).life, 20);
}

/// Rules 106.6 / 603.7a: "When that mana is spent to cast a creature spell,
/// you gain 1 life" triggers as the spell is cast, once for each such mana
/// spent, and not for another kind of spell.
#[test]
fn rule_106_6_an_effect_when_that_mana_is_spent() {
    let land = || {
        CardDefinition::land(OracleId::new("test-chapel"), "Test Chapel").with_ability(
            Ability::mana_ability(
                vec![Cost::Tap],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red]),
                    restriction: None,
                    rider: Some(mtg_engine::mana::ManaRider::WhenSpent {
                        this_turn: false,
                        spells: ObjectFilter::spell().with_type(CardType::Creature),
                        effect: Box::new(Effect::gain_life(1)),
                        on_ability: None,
                    }),
                    persistent: false,
                },
            ),
        )
    };
    let two = |card: CardDefinition| {
        let id = card.oracle_id.clone().unwrap();
        let s = Scenario::new()
            .permanent(P0, land())
            .card_in_hand(P0, card)
            .build();
        let land = s.battlefield[0];
        cast(&s, P0, &id, vec![], Payment::tap(&[land]))
    };
    let s = two(CardDefinition::creature(
        OracleId::new("test-pilgrim"),
        "Pilgrim",
        "{2}",
        &[],
        1,
        1,
    ));
    assert_eq!(s.stack.len(), 3, "both triggers above the spell");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
    let s = two(
        CardDefinition::sorcery(OracleId::new("test-hymn"), "Hymn", "{2}")
            .spell(vec![], Effect::gain_life(3)),
    );
    assert_eq!(s.stack.len(), 1);
}

// Which of the mana in the pool pays, asked of the player (`mana_choice`).

/// The ways to pay, as the mana each takes: "BR", the automatic one first.
fn mana_ways(s: &GameState, action: &GameAction) -> Option<Vec<String>> {
    let choice = queries::mana_choice(s, action)?;
    // Each is accepted as it's given, and spends just that mana.
    let had = s.player(action.player()).mana_pool.total() as usize;
    let mut left = vec![];
    for way in &choice.ways {
        let mut a = choice.action.clone();
        let payment = match &mut a {
            GameAction::CastSpell { payment, .. }
            | GameAction::ActivateAbility { payment, .. }
            | GameAction::PayCost {
                payment: Some(payment),
                ..
            } => payment,
            _ => unreachable!(),
        };
        payment.pool = Some(way.clone());
        let after = apply(s, a, &ApplyFlags::NONE).unwrap();
        let pool = &after.player(P0).mana_pool.units;
        assert_eq!(pool.len(), choice.mana.len() - way.len());
        assert!(choice.mana.len() >= had);
        assert!(!left.contains(pool), "two ways leave the same mana");
        left.push(pool.clone());
    }
    let auto = apply(s, choice.action.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(
        auto.player(P0).mana_pool.units,
        left[0],
        "the first way is what's paid when none is named"
    );
    let letters = |way: &Vec<usize>| {
        way.iter()
            .map(|i| choice.mana[*i].symbol.trim_matches(['{', '}']))
            .collect()
    };
    Some(choice.ways.iter().map(letters).collect())
}

fn sorted(mut ways: Vec<String>) -> Vec<String> {
    ways.sort();
    ways
}

#[test]
fn which_mana_pays_is_asked_when_it_changes_whats_left() {
    // Rules 106.4 / 601.2g-h. Hungry Ghoul costs {1}{B}.
    let cast = |mana: &[(ManaType, u32)]| {
        let s = mana
            .iter()
            .fold(Scenario::new().hand(P0, &[HUNGRY_GHOUL]), |s, (kind, n)| {
                s.mana(P0, *kind, *n)
            })
            .build();
        let card = s.find_in_hand(P0, &HUNGRY_GHOUL).unwrap();
        mana_ways(&s, &GameAction::cast(P0, card).build())
    };
    use ManaType::*;
    let ways = cast(&[(Black, 2), (Red, 1)]).unwrap();
    assert_eq!(sorted(ways), ["BB", "BR"]);
    let ways = cast(&[(Black, 1), (Red, 2), (Green, 1)]).unwrap();
    assert_eq!(sorted(ways), ["BG", "BR"]);
    // All of it pays, what's left is the same, or it can't be paid.
    assert_eq!(cast(&[(Black, 1), (Red, 1)]), None);
    assert_eq!(cast(&[(Black, 1), (Red, 3)]), None);
    assert_eq!(cast(&[(Black, 3)]), None);
    assert_eq!(cast(&[(Red, 3)]), None);
}

/// A permanent with "[cost]: You gain 1 life" and `lands`' mana abilities.
fn sink(cost: &str) -> CardDefinition {
    CardDefinition::land(OracleId::new("test-sink"), "Sink").with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
        vec![],
        Effect::gain_life(1),
    ))
}

/// A land with "{T}: Add [mana]", and what's said of that mana.
fn land_adding(
    mana: &[ManaType],
    restriction: Option<ManaRestriction>,
    rider: Option<ManaRider>,
) -> CardDefinition {
    CardDefinition::land(OracleId::new("test-land"), "Land").with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(mana.to_vec()),
            restriction,
            rider,
            persistent: false,
        },
    ))
}

/// The ways to pay for the ability of `sink(cost)` with `floating`, and
/// with the mana of `land`, tapped for it already or not.
fn sink_ways(
    cost: &str,
    floating: &[(ManaType, u32)],
    land: Option<(CardDefinition, bool)>,
) -> Option<Vec<String>> {
    let mut s = Scenario::new().permanent(P0, sink(cost));
    for (kind, n) in floating {
        s = s.mana(P0, *kind, *n);
    }
    let tapped = land.as_ref().is_some_and(|(_, tapped)| *tapped);
    if let Some((land, _)) = land {
        s = s.permanent(P0, land);
    }
    let mut s = s.build();
    if tapped {
        let land = s.find_on_battlefield_named(P0, "Land").unwrap();
        s = act(&s, GameAction::activate(P0, land, 0).build());
    }
    let sink = s.find_on_battlefield_named(P0, "Sink").unwrap();
    mana_ways(&s, &GameAction::activate(P0, sink, 0).build())
}

#[test]
fn which_mana_pays_is_asked_for_any_cost() {
    use ManaType::*;
    let ways = |cost, floating: &[(ManaType, u32)]| sink_ways(cost, floating, None).map(sorted);
    let some = |ways: &[&str]| Some(ways.iter().map(|w| w.to_string()).collect::<Vec<_>>());
    assert_eq!(ways("{1}", &[(Black, 2), (Red, 1)]), some(&["B", "R"]));
    // Rule 107.4e: a hybrid symbol takes either half; one with a number in
    // it one mana or two.
    let three = [(Black, 1), (Red, 1), (Green, 1)];
    assert_eq!(ways("{B/R}", &three), some(&["B", "R"]));
    let s = Scenario::new()
        .permanent(P0, sink("{1}"))
        .mana(P0, Red, 1)
        .mana(P0, Black, 2)
        .mana(P0, Red, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Sink").unwrap();
    let choice = queries::mana_choice(&s, &GameAction::activate(P0, id, 0).build()).unwrap();
    assert_eq!(choice.alike, [0, 1, 1, 0]);
    assert_eq!(ways("{2/B}", &three), some(&["B", "BG", "BR", "RG"]));
    // Rule 107.4c: {C} takes only colorless mana.
    assert_eq!(ways("{C}", &[(Colorless, 1), (Red, 2)]), None);
}

#[test]
fn which_mana_pays_counts_what_the_lands_tapped_for_it_add() {
    // One red floating and a land that adds {C}{C}: for {2}, one of the
    // three is left over.
    use ManaType::*;
    let land = || land_adding(&[Colorless, Colorless], None, None);
    let ways = sink_ways("{2}", &[(Red, 1)], Some((land(), false))).unwrap();
    assert_eq!(sorted(ways), ["CC", "RC"]);
    // The same once it's been tapped, by hand.
    let ways = sink_ways("{2}", &[(Red, 1)], Some((land(), true))).unwrap();
    assert_eq!(sorted(ways), ["CC", "RC"]);
    assert_eq!(sink_ways("{3}", &[(Red, 1)], Some((land(), false))), None);
}

#[test]
fn which_mana_pays_tells_mana_with_more_to_it_apart() {
    // Rule 106.6: mana that gives a creature haste isn't like other mana of
    // its type; mana that can't be spent on this isn't offered.
    use ManaType::*;
    let creature = || ObjectFilter::spell().with_type(CardType::Creature);
    let haste = ManaRider::SpellGainsKeyword {
        spells: creature(),
        keyword: Keyword::Haste,
        lasts: false,
    };
    let only = ManaRestriction {
        spells: Some(creature()),
        ..ManaRestriction::default()
    };
    let bonus = land_adding(&[Red], None, Some(haste));
    let ways = sink_ways("{1}", &[(Red, 1)], Some((bonus, true)));
    assert_eq!(ways.unwrap(), ["R", "R"]);
    let restricted = land_adding(&[Red], Some(only), None);
    assert_eq!(
        sink_ways("{1}", &[(Red, 1)], Some((restricted.clone(), true))),
        None
    );
    let s = Scenario::new().permanent(P0, restricted).build();
    let land = s.find_on_battlefield_named(P0, "Land").unwrap();
    let s = act(&s, GameAction::activate(P0, land, 0).build());
    let [view] = &queries::mana_view(&s, P0)[..] else {
        panic!("one mana")
    };
    assert!(view.restricted && !view.bonus);
    assert_eq!((view.kind, view.symbol.as_str()), (Red, "{R}"));
}

#[test]
fn mana_with_more_to_it_says_so_in_its_cards_words() {
    // Rule 106.6. The words are the source's, or those of what gave it the
    // ability; plain mana has none.
    let text = |s: &GameState| {
        let views = queries::mana_view(s, P0);
        views.into_iter().map(|v| v.text).collect::<Vec<_>>()
    };
    let tapped = |card: OracleId, ability: usize| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Red, 1)
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        act(&s, GameAction::activate(P0, id, ability).build())
    };
    let orb = tapped(CARNELIAN_ORB_OF_DRAGONKIND, 0);
    let haste =
        "If that mana is spent on a Dragon creature spell, it gains haste until end of turn.";
    assert_eq!(text(&orb), [None, Some(haste.to_string())]);
    let hall = tapped(HALL_OF_THE_BANDIT_LORD, 1);
    let haste = "If that mana is spent on a creature spell, it gains haste.";
    assert_eq!(text(&hall), [None, Some(haste.to_string())]);
    // Mana that's kept, in the words of the ability that makes it (rule
    // 702.189a).
    let king = CardDefinition::creature(OracleId::new("test-king"), "King", "{R}", &[], 1, 1)
        .with_ability(Ability::firebending(1));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, king)
        .build();
    let king = s.find_on_battlefield_named(P0, "King").unwrap();
    let s = resolve_top(&attack(&s, P0, &[king], P1));
    let kept = "This mana lasts until end of combat.".to_string();
    assert_eq!(text(&s), [Some(kept)]);
}

#[test]
fn which_mana_pays_an_x_is_asked() {
    // Rule 107.3a: with X chosen as it's cast, what it comes to is what the
    // question names.
    let spell = CardDefinition::sorcery(OracleId::new("test-blaze"), "Blaze", "{X}{1}{R}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Blaze").unwrap();
    let action = GameAction::cast(P0, card).x(2).build();
    let ways = mana_ways(&s, &action).unwrap();
    assert_eq!(sorted(ways), ["RRUU", "RUUU"]);
    let choice = queries::mana_choice(&s, &action).unwrap();
    assert_eq!(choice.prompt, "Pay {3}{R}");
}

#[test]
fn which_mana_pays_an_x_decided_by_the_mana_is_asked() {
    // Rules 107.3f / 118.12: "you may pay {X}{R}" as an effect resolves: the
    // mana paid says how much X is, all of it unless some is kept.
    let spell = CardDefinition::sorcery(OracleId::new("test-tithe"), "Tithe", "{0}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{X}{R}").unwrap(),
                life: 0,
            },
            then: Some(Box::new(Effect::gain_life(1))),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Tithe").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let pay = GameAction::PayCost {
        player: P0,
        payment: Some(Payment::from_pool()),
    };
    assert_eq!(mana_ways(&s, &pay).unwrap(), ["UR", "R"]);
    assert_eq!(queries::mana_choice(&s, &pay).unwrap().prompt, "Pay {X}{R}");
}

#[test]
fn which_mana_pays_a_big_cost_is_found_among_much_mana() {
    // Six kinds of mana, four of each, for {5}: every way there is.
    let floating = ManaType::ALL.map(|kind| (kind, 4));
    let ways = sink_ways("{5}", &floating, None).unwrap();
    assert_eq!(ways.len(), 246);
}
