//! Behaviour tests for the colorless cards of Commander Legends (CMR).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Bladegriff Prototype -----

fn chooses(s: &GameState, player: PlayerId, target: ObjectId) -> Result<GameState, InvalidAction> {
    assert_eq!(s.pending.as_ref().unwrap().player(), player);
    let targets = vec![Target::Object(target)];
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
}

/// The damaged player chooses which of their nonland permanents, and the
/// ability is still its controller's.
#[test]
fn bladegriff_prototype_has_the_damaged_player_choose() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADEGRIFF_PROTOTYPE, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, MOX_RUBY, FOREST])
        .build();
    let s = at_declare_attackers(&s);
    let griffin = bf(&s, P0, &BLADEGRIFF_PROTOTYPE);
    let s = attack(&s, P0, &[griffin], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 17);
    assert!(chooses(&s, P1, bf(&s, P1, &FOREST)).is_err(), "nonland");
    assert!(chooses(&s, P1, bf(&s, P0, &SOL_RING)).is_err());
    let s = chooses(&s, P1, bf(&s, P1, &MOX_RUBY)).unwrap();
    assert_eq!(s.stack.last().unwrap().controller, P0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &MOX_RUBY).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Its damage redirected to its controller: they choose, still among an
/// opponent's permanents.
#[test]
fn bladegriff_prototype_dealing_its_controller_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLADEGRIFF_PROTOTYPE, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, MOX_RUBY])
        .hand(P1, &[CAPTAINS_MANEUVER])
        .mana(P1, ManaType::Red, 4)
        .mana(P1, ManaType::White, 1)
        .build();
    let griffin = bf(&s, P0, &BLADEGRIFF_PROTOTYPE);
    let s = attack(&s, P0, &[griffin], P1);
    let s = act(&s, GameAction::pass(P0));
    let faces = vec![Target::Player(P1), Target::Player(P0)];
    let s = cast_x(&s, P1, &CAPTAINS_MANEUVER, faces, 3, Payment::from_pool());
    let s = advance_until(&resolve_top(&s), |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
    assert!(chooses(&s, P0, bf(&s, P0, &SOL_RING)).is_err());
    let s = resolve_top(&chooses(&s, P0, bf(&s, P1, &HILL_GIANT)).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.stack.is_empty(), "triggered once");
}

// ----- Horizon Stone -----

/// Your unspent mana, and only yours, becomes colorless and stays, turn
/// after turn, until the Stone is gone.
#[test]
fn horizon_stone_keeps_your_unspent_mana_as_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[HORIZON_STONE])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 1)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let pool = |s: &GameState, p| {
        let pool = &s.player(p).mana_pool;
        (pool.get(ManaType::Colorless), pool.total())
    };
    assert_eq!(pool(&s, P0), (2, 2));
    assert_eq!(pool(&s, P1), (0, 0));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(pool(&s, P0), (2, 2));
    let s = Scenario::new()
        .hand(P1, &[SHATTER])
        .mana(P1, ManaType::Red, 2)
        .add_to(&s);
    let stone = Target::Object(bf(&s, P0, &HORIZON_STONE));
    let s = play(&s, P1, &SHATTER, vec![stone]);
    assert_eq!(pool(&s, P0), (2, 2), "until the phase ends");
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(pool(&s, P0), (0, 0));
}

/// Ruling: mana that becomes colorless keeps its restrictions.
#[test]
fn horizon_stone_keeps_what_the_mana_may_be_spent_on() {
    let mut s = Scenario::new().battlefield(P0, &[HORIZON_STONE]).build();
    let restriction = Some(mana::ManaRestriction::only_cumulative_upkeep());
    s.player_mut(P0).mana_pool.add_unit(mana::ManaUnit {
        restriction: restriction.clone(),
        ..mana::ManaUnit::plain(ManaType::Green)
    });
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let units = &s.player(P0).mana_pool.units;
    assert_eq!(units.len(), 1);
    assert_eq!(units[0].kind, ManaType::Colorless);
    assert_eq!(units[0].restriction, restriction);
}

// ----- Ingenuity Engine -----

/// Ruling: it can be sacrificed, the target, or both (to no effect).
#[test]
fn ingenuity_engine_returns_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[INGENUITY_ENGINE, SOL_RING])
        .battlefield(P1, &[MOX_RUBY])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let engine = bf(&s, P0, &INGENUITY_ENGINE);
    let ring = bf(&s, P0, &SOL_RING);
    let mox = bf(&s, P1, &MOX_RUBY);
    let i = ability_index(&s, engine, "Sacrifice an artifact");
    let go = |sacrificed, target| {
        let targets = vec![Target::Object(target)];
        activate(&s, P0, engine, i, targets, sacrificing(sacrificed)).map(|s| resolve_top(&s))
    };
    assert!(go(ring, mox).is_err(), "artifact you control");
    assert!(go(mox, ring).is_err());
    let s1 = go(engine, ring).unwrap();
    assert!(s1.find_in_hand(P0, &SOL_RING).is_some());
    let s2 = go(ring, engine).unwrap();
    assert!(s2.find_in_hand(P0, &INGENUITY_ENGINE).is_some());
    let s3 = go(engine, engine).unwrap();
    assert!(s3.find_in_graveyard(P0, &INGENUITY_ENGINE).is_some());
    assert!(s3.player(P0).hand.is_empty());
}

// ----- Maelstrom Colossus, Ingenuity Engine -----

#[test]
fn the_cascade_artifacts_cast_the_first_cheaper_card() {
    for (card, cost) in [(MAELSTROM_COLOSSUS, 8), (INGENUITY_ENGINE, 7)] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[FOREST, card.clone(), LAVA_AXE, FOREST])
            .mana(P0, ManaType::Colorless, cost)
            .build();
        let s = cast(&s, P0, &card, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        assert!(
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::CastIfAble { .. },
                    ..
                })
            ),
            "{:?}",
            s.pending
        );
        let axe = exiled(&s, &LAVA_AXE);
        let face = vec![Target::Player(P1)];
        let s = resolve_stack(&cast_from(&s, P0, axe, face, free()).unwrap());
        assert_eq!(s.player(P1).life, 15);
        assert!(s.find_on_battlefield(P0, &card).is_some());
        assert_eq!(s.player(P0).library.len(), 3);
    }
}

// ----- Jeweled Lotus -----

/// Rule 903.3: with no commander, its mana can't be spent on any spell.
#[test]
fn jeweled_lotus_mana_is_only_for_your_commander() {
    let table = |lotus: CardDefinition| {
        let s = Scenario::new()
            .permanent(P0, lotus)
            .hand(P0, &[HILL_GIANT, GRAY_OGRE])
            .build();
        let lotus = s.permanents().next().unwrap().id;
        activate_for_mana(&s, P0, lotus, 0, Payment::default(), ManaType::Red).unwrap()
    };
    let ogre = |s: &GameState| {
        let card = s.find_in_hand(P0, &GRAY_OGRE).unwrap();
        cast_from(s, P0, card, vec![], Payment::from_pool())
    };
    let s = table(cards::card(&JEWELED_LOTUS).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    assert!(s.find_in_graveyard(P0, &JEWELED_LOTUS).is_some());
    assert!(ogre(&s).is_err());
    assert!(ogre(&table(with_commanders(&JEWELED_LOTUS))).is_ok());
}

// ----- The Prismatic Piper -----

/// It isn't a commander here, so no color was chosen for it.
#[test]
fn the_prismatic_piper_is_colorless() {
    let s = Scenario::new()
        .hand(P0, &[THE_PRISMATIC_PIPER])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = play(&s, P0, &THE_PRISMATIC_PIPER, vec![]);
    let piper = bf(&s, P0, &THE_PRISMATIC_PIPER);
    assert!(s.characteristics(piper).unwrap().colors.is_empty());
    assert_eq!(pt(&s, piper), (3, 3));
    assert!(s.has_keyword(piper, Keyword::Partner));
}

#[test]
fn staunch_throneguard_crowns_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[STAUNCH_THRONEGUARD])
        .mana(P0, ManaType::Colorless, 5)
        .monarch(P1)
        .build();
    let s = resolve_top(&play(&s, P0, &STAUNCH_THRONEGUARD, vec![]));
    assert_eq!(s.monarch, Some(P0));
    assert!(s.has_keyword(bf(&s, P0, &STAUNCH_THRONEGUARD), Keyword::Vigilance));
}
