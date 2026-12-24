//! Behaviour tests for the red Final Fantasy Commander (FIC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Whether P0 may choose these targets for the trigger waiting for them.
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

/// Runs to the beginning of combat, its triggers put on the stack (or their
/// targets asked for).
fn to_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::BeginningOfCombat)
}

/// Paying from the pool for an alternative cost, with what else it takes.
fn alternatively(alternative: AlternativeCost, additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(alternative),
        additional,
        ..Payment::from_pool()
    }
}

/// Avalanche of Sector 7: "Menace. Avalanche of Sector 7's power is equal to
/// the number of artifacts your opponents control." It applies in all zones.
#[test]
fn avalanche_of_sector_7_counts_the_opponents_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[AVALANCHE_OF_SECTOR_7, SOL_RING])
        .hand(P0, &[AVALANCHE_OF_SECTOR_7])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, BEAR_CUB])
        .build();
    let avalanche = bf(&s, P0, &AVALANCHE_OF_SECTOR_7);
    assert_eq!(pt(&s, avalanche), (2, 3), "not your own Sol Ring");
    assert!(s.has_keyword(avalanche, Keyword::Menace));
    let in_hand = s.find_in_hand(P0, &AVALANCHE_OF_SECTOR_7).unwrap();
    assert_eq!(s.power(in_hand), Some(2), "in every zone");
}

/// Avalanche of Sector 7: "Whenever an opponent activates an ability of an
/// artifact they control, Avalanche of Sector 7 deals 1 damage to that
/// player": mana abilities too, even one that sacrifices the artifact.
#[test]
fn avalanche_of_sector_7_punishes_artifact_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AVALANCHE_OF_SECTOR_7, SOL_RING])
        .battlefield(
            P1,
            &[SOL_RING, LOTUS_PETAL, FOREST, LEONIN_SCIMITAR, BEAR_CUB],
        )
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let after = resolve_stack(&activate(&s, P1, ring, 0, vec![], Payment::default()).unwrap());
    assert_eq!(after.player(P1).life, 19, "a mana ability");

    let petal = bf(&s, P1, &LOTUS_PETAL);
    let after = activate_for_mana(&s, P1, petal, 0, Payment::default(), ManaType::Red).unwrap();
    assert!(after.find_on_battlefield(P1, &LOTUS_PETAL).is_none());
    assert_eq!(resolve_stack(&after).player(P1).life, 19, "sacrificed");

    let cub = bf(&s, P1, &BEAR_CUB);
    let after = use_ability(&s, P1, &LEONIN_SCIMITAR, "Equip", vec![obj(cub)]).unwrap();
    assert_eq!(after.stack.len(), 2, "above the equip ability");
    assert_eq!(resolve_stack(&after).player(P1).life, 19);

    let forest = bf(&s, P1, &FOREST);
    let after = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert!(after.stack.is_empty(), "not an artifact");
}

/// Avalanche of Sector 7: your own activations don't matter.
#[test]
fn avalanche_of_sector_7_ignores_your_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[AVALANCHE_OF_SECTOR_7, SOL_RING])
        .build();
    let ring = bf(&s, P0, &SOL_RING);
    let s = activate(&s, P0, ring, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Cait Sith: at the beginning of combat with these cards on top of the
/// library, its trigger resolved up to the scry.
fn cait_sith_scries(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CAIT_SITH_FORTUNE_TELLER, BEAR_CUB])
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, library)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&to_combat(&s));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    s
}

/// Cait Sith: "scry 1, then exile the top card of your library. You may play
/// that card this turn. When you exile a card this way, target creature you
/// control gets +X/+0 until end of turn, where X is that card's mana value."
#[test]
fn cait_sith_exiles_plays_and_pumps() {
    let s = keep_all(&cait_sith_scries(&[HILL_GIANT, SHOCK]));
    let giant = exiled(&s, &HILL_GIANT);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(refused_targets(&s, vec![obj(theirs)]), "one you control");
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!(pt(&s, cub), (6, 2));
    // A creature card, only as you could cast it: in a main phase.
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(cast_from(&s, P0, giant, vec![], Payment::tap(&lands)).is_err());
    let main = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let played = cast_from(&main, P0, giant, vec![], Payment::tap(&lands)).unwrap();
    assert!(
        resolve_top(&played)
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_some()
    );
    // Only this turn, the pump too.
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&next, cub), (2, 2));
    let mine = advance_until(&s, |s| {
        s.turn.number > 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&mine, P0, giant, vec![], Payment::tap(&lands)).is_err());
}

/// Cait Sith: the scry may put the first card on the bottom; a land card
/// has mana value 0, and is played as your land for the turn.
#[test]
fn cait_sith_bottoms_a_card_and_exiles_a_land() {
    let s = cait_sith_scries(&[HILL_GIANT, FOREST]);
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.player(P0).library.last(), Some(&giant));
    let forest = exiled(&s, &FOREST);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!(pt(&s, cub), (2, 2));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Cait Sith: the exiled card may be cast before the pump resolves (an
/// instant); X is still its mana value.
#[test]
fn cait_sith_pumps_even_if_the_card_was_cast_in_response() {
    let s = keep_all(&cait_sith_scries(&[LIGHTNING_BOLT]));
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&lands[..1]),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(pt(&s, cub), (3, 2));
}

/// Cait Sith: with an empty library nothing is exiled, so nothing triggers.
#[test]
fn cait_sith_with_an_empty_library() {
    let s = Scenario::new()
        .battlefield(P0, &[CAIT_SITH_FORTUNE_TELLER])
        .build();
    let mut s = resolve_top(&to_combat(&s));
    if s.pending.is_some() {
        s = keep_all(&s);
    }
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Duelist's Flame: a blocked Bear Cub, in the declare blockers step.
fn cub_blocked(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[DUELISTS_FLAME])
        .battlefield(P1, &[MEMNITE])
        .library(P0, library)
        .unknown_library(P1, 3)
        .build();
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&s, P0, &[cub, giant], P1));
    block(&s, P1, bf(&s, P1, &MEMNITE), cub)
}

/// Duelist's Flame: "target blocked creature you control gets +X/+0 and
/// gains trample and "Whenever this creature deals combat damage to a
/// player, look at that many cards from the top of your library. Exile up to
/// one nonland card from among them and put the rest on the bottom of your
/// library in a random order. You may cast the exiled card without paying
/// its mana cost.""
#[test]
fn duelists_flame_looks_at_as_many_cards_as_the_damage() {
    let s = cub_blocked(&[FOREST, SHOCK, SERRA_ANGEL, FOREST, LAVA_SPIKE]);
    let cub = bf(&s, P0, &BEAR_CUB);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    // 2 + 3 power, 1 to Memnite: 4 to the player (and the Giant's 3).
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DUELISTS_FLAME,
        vec![obj(cub)],
        3,
        Payment::tap(&lands),
    ));
    assert_eq!(pt(&s, cub), (5, 2));
    assert!(s.has_keyword(cub, Keyword::Trample));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 13);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards {
            looked, candidates, ..
        },
        ..
    }) = &s.pending
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 4);
    assert_eq!(candidates.len(), 2, "nonland cards");
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    // None may be exiled.
    let none = choose(&s, P0, vec![]);
    assert!(none.pending.is_none());
    assert_eq!(none.player(P0).library.len(), 5);
    // Or one, cast at once though it's combat.
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.player(P0).library.len(), 4);
    let angel = exiled(&s, &SERRA_ANGEL);
    let declined = option(&s, P0, 0);
    assert_eq!(exiled(&declined, &SERRA_ANGEL), angel, "it stays in exile");
    assert!(cast_from(&declined, P0, angel, vec![], free()).is_err());
    let s = resolve_stack(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Duelist's Flame: only a blocked creature you control.
#[test]
fn duelists_flame_targets_a_blocked_creature_you_control() {
    let s = cub_blocked(&[FOREST]);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    for wrong in [bf(&s, P0, &HILL_GIANT), bf(&s, P1, &MEMNITE)] {
        assert!(
            try_cast(
                &s,
                P0,
                &DUELISTS_FLAME,
                vec![obj(wrong)],
                Payment::tap(&lands[..2])
            )
            .is_err()
        );
    }
}

/// Gau: "Rage — Whenever Gau attacks, put a +1/+1 counter on it. At the
/// beginning of each end step, if a card left your graveyard this turn, Gau
/// deals damage equal to its power to each opponent."
#[test]
fn gau_grows_and_burns_when_a_card_left_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GAU_FERAL_YOUTH])
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[RAISE_DEAD])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let gau = bf(&s, P0, &GAU_FERAL_YOUTH);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let swamp = bf(&s, P0, &SWAMP);
    let raised = resolve_top(&cast(
        &s,
        P0,
        &RAISE_DEAD,
        vec![obj(cub)],
        Payment::tap(&[swamp]),
    ));
    let hit = resolve_stack(&hit_unblocked(&raised, gau));
    assert_eq!(pt(&hit, gau), (3, 3));
    assert_eq!(hit.player(P1).life, 17);
    assert_eq!(through_end_step(&hit).player(P1).life, 14);
    // Nothing left the graveyard: no trigger.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

/// Gau: each end step, the opponent's too; its power as it last existed if
/// it's gone by then.
#[test]
fn gau_triggers_on_the_opponents_turn_and_after_dying() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PostcombatMain)
        .battlefield(P0, &[GAU_FERAL_YOUTH])
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P1, &[MOUNTAIN])
        .graveyard(P0, &[THINK_TWICE])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 3)
        .build();
    let gau = bf(&s, P0, &GAU_FERAL_YOUTH);
    let twice = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&islands)
    };
    let s = resolve_stack(&cast_from(&s, P0, twice, vec![], flashback).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = cast(&s, P1, &SHOCK, vec![obj(gau)], Payment::tap(&[mountain]));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GAU_FERAL_YOUTH).is_some());
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// Gogo: at the beginning of combat, its trigger aimed at `card`, resolved
/// up to the choice.
fn gogo_mimics(card: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GOGO_MYSTERIOUS_MIME, card.clone()])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = to_combat(&s);
    let gogo = bf(&s, P0, &GOGO_MYSTERIOUS_MIME);
    assert!(refused_targets(&s, vec![obj(gogo)]), "another");
    assert!(refused_targets(&s, vec![obj(bf(&s, P1, &HILL_GIANT))]));
    choose_targets(&s, P0, vec![obj(bf(&s, P0, card))])
}

/// Gogo: "you may have Gogo become a copy of another target creature you
/// control until end of turn, except its name is Gogo, Mysterious Mime. If
/// you do, Gogo and that creature each get +2/+0 and gain haste until end of
/// turn and attack this turn if able."
#[test]
fn gogo_becomes_a_copy_and_both_must_attack() {
    let s = resolve_top(&gogo_mimics(&SERRA_ANGEL));
    let gogo = bf(&s, P0, &GOGO_MYSTERIOUS_MIME);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let yes = option(&s, P0, 1);
    for id in [gogo, angel] {
        assert_eq!(pt(&yes, id), (6, 4));
        assert!(yes.has_keyword(id, Keyword::Flying));
        assert!(yes.has_keyword(id, Keyword::Haste));
    }
    let name = &yes.characteristics(gogo).unwrap().name;
    assert_eq!(name, "Gogo, Mysterious Mime");
    let attack_step = to_declare_attackers(&yes);
    assert!(try_declare_attack(&attack_step, P0, &[], P1).is_err());
    assert!(try_declare_attack(&attack_step, P0, &[angel], P1).is_err());
    let s2 = attack(&attack_step, P0, &[gogo, angel], P1);
    let next = advance_until(&s2, |s| s.turn.active_player == P1);
    assert_eq!(next.player(P1).life, 8);
    assert_eq!(pt(&next, gogo), (2, 2), "itself again");
    assert_eq!(pt(&next, angel), (4, 4));
    // Declining does nothing at all.
    let no = option(&s, P0, 0);
    assert_eq!((pt(&no, gogo), pt(&no, angel)), ((2, 2), (4, 4)));
    assert!(try_declare_attack(&to_declare_attackers(&no), P0, &[], P1).is_ok());
}

/// Gogo: copying a legendary creature, it's legendary too, but by its name
/// the legend rule leaves both.
#[test]
fn gogo_and_the_legend_it_copies_both_stay() {
    let s = gogo_mimics(&SABIN_MASTER_MONK);
    let gogo = bf(&s, P0, &GOGO_MYSTERIOUS_MIME);
    let sabin = bf(&s, P0, &SABIN_MASTER_MONK);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, sabin), (6, 3));
    assert_eq!(pt(&s, gogo), (6, 3));
    assert!(s.has_keyword(gogo, Keyword::DoubleStrike));
    assert!(
        s.characteristics(gogo)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
}

/// Gogo: a copy of an animated land isn't a creature by itself, but it still
/// gets +2/+0, once it is one.
#[test]
fn gogo_copies_an_animated_land() {
    let s = Scenario::new()
        .battlefield(P0, &[GOGO_MYSTERIOUS_MIME, MUTAVAULT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let vault = bf(&s, P0, &MUTAVAULT);
    let gogo = bf(&s, P0, &GOGO_MYSTERIOUS_MIME);
    let animate = |s: &GameState, id: ObjectId, payment: Payment| {
        let i = ability_index(s, id, "becomes a 2/2");
        resolve_top(&activate(s, P0, id, i, vec![], payment).unwrap())
    };
    let s = animate(&s, vault, Payment::from_pool());
    let s = to_combat(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(vault)]));
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, vault), (4, 2));
    let types = &s.characteristics(gogo).unwrap().types;
    assert!(types.contains(&CardType::Land) && !types.contains(&CardType::Creature));
    let s = animate(&s, gogo, Payment::tap(&[vault]));
    assert_eq!(pt(&s, gogo), (4, 2));
}

/// Gogo: gone before its ability resolves, it can't become a copy, so
/// nothing happens to the other creature.
#[test]
fn gogo_gone_leaves_the_target_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[GOGO_MYSTERIOUS_MIME, SERRA_ANGEL, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let s = to_combat(&s);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let gogo = bf(&s, P0, &GOGO_MYSTERIOUS_MIME);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = cast(&s, P0, &SHOCK, vec![obj(gogo)], Payment::tap(&[mountain]));
    let s = resolve_stack(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(pt(&s, angel), (4, 4));
    assert!(!s.has_keyword(angel, Keyword::Haste));
}

/// Mega Flare: "For each opponent, choose up to one target creature that
/// player controls. Mega Flare deals damage equal to the greatest power
/// among creatures you control to each of the chosen creatures."
#[test]
fn mega_flare_deals_your_greatest_power() {
    let s = Scenario::new()
        .hand(P0, &[MEGA_FLARE])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 8)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let mine = bf(&s, P0, &BEAR_CUB);
    let refused = try_cast(&s, P0, &MEGA_FLARE, vec![obj(mine)], Payment::from_pool());
    assert!(refused.is_err());
    let plain = resolve_top(&cast(
        &s,
        P0,
        &MEGA_FLARE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.object(angel).unwrap().damage, 3);
    assert_eq!(plain.permanents_controlled_by(P0).len(), 2, "no Dragon");
    // Up to one: none.
    let none = resolve_top(&cast(&s, P0, &MEGA_FLARE, vec![], Payment::from_pool()));
    assert_eq!(none.object(angel).unwrap().damage, 0);
    // Kicked: the 6/6 Dragon is there before the damage.
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &MEGA_FLARE, vec![obj(angel)], kicked));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let dragon = *s.permanents_controlled_by(P0).last().unwrap();
    assert_eq!(pt(&s, dragon), (6, 6));
    assert!(s.has_keyword(dragon, Keyword::Flying));
}

/// Mega Flare with no creatures of your own: no damage.
#[test]
fn mega_flare_with_no_creatures_deals_none() {
    let s = Scenario::new()
        .hand(P0, &[MEGA_FLARE])
        .battlefield(P1, &[MEMNITE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let memnite = bf(&s, P1, &MEMNITE);
    let s = cast(
        &s,
        P0,
        &MEGA_FLARE,
        vec![obj(memnite)],
        Payment::from_pool(),
    );
    assert!(resolve_top(&s).find_on_battlefield(P1, &MEMNITE).is_some());
}

/// Sabin: "Double strike. Blitz—{2}{R}{R}, Discard a card. You may cast this
/// card from your graveyard using its blitz ability."
#[test]
fn sabin_blitzes_from_hand_and_graveyard() {
    let position = Scenario::new()
        .hand(P0, &[SABIN_MASTER_MONK, FOREST])
        .graveyard(P0, &[SABIN_MASTER_MONK])
        .mana(P0, ManaType::Red, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forest = position.find_in_hand(P0, &FOREST).unwrap();
    let blitz = || {
        alternatively(
            AlternativeCost::Blitz,
            vec![AdditionalCost::Discard(forest)],
        )
    };
    let in_hand = position.find_in_hand(P0, &SABIN_MASTER_MONK).unwrap();
    let in_graveyard = position.find_in_graveyard(P0, &SABIN_MASTER_MONK).unwrap();
    for card in [in_hand, in_graveyard] {
        let undiscarded = alternatively(AlternativeCost::Blitz, vec![]);
        assert!(cast_from(&position, P0, card, vec![], undiscarded).is_err());
        let s = cast_from(&position, P0, card, vec![], blitz()).unwrap();
        assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "discarded");
        let s = resolve_top(&s);
        let sabin = bf(&s, P0, &SABIN_MASTER_MONK);
        assert_eq!(pt(&s, sabin), (4, 3));
        assert!(s.has_keyword(sabin, Keyword::DoubleStrike));
        assert!(s.has_keyword(sabin, Keyword::Haste));
        let cards = s.player(P0).hand.len();
        let s = through_end_step(&s);
        assert!(s.find_on_battlefield(P0, &SABIN_MASTER_MONK).is_none());
        assert_eq!(s.player(P0).hand.len(), cards + 1, "it died: draw");
    }
    // For its mana cost, only from hand; then it stays.
    assert!(cast_from(&position, P0, in_graveyard, vec![], Payment::from_pool()).is_err());
    let s = cast_from(&position, P0, in_hand, vec![], Payment::from_pool()).unwrap();
    let s = through_end_step(&resolve_top(&s));
    let sabin = bf(&s, P0, &SABIN_MASTER_MONK);
    assert!(!s.has_keyword(sabin, Keyword::Haste));
}

/// Snort: "Each player may discard their hand and draw five cards. Then
/// Snort deals 5 damage to each opponent who discarded their hand this way."
#[test]
fn snort_burns_an_opponent_who_discards() {
    let s = Scenario::new()
        .hand(P0, &[SNORT, FOREST])
        .hand(P1, &[ISLAND, PLAINS])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 7)
        .unknown_library(P1, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &SNORT, vec![], Payment::from_pool()));
    for (you, they) in [(1, 1), (1, 0), (0, 1), (0, 0)] {
        let s = option(&option(&s, P0, you), P1, they);
        assert!(s.pending.is_none() && s.stack.is_empty());
        assert_eq!(s.player(P0).hand.len(), if you == 1 { 5 } else { 1 });
        assert_eq!(s.player(P1).hand.len(), if they == 1 { 5 } else { 2 });
        assert_eq!(s.player(P0).life, 20);
        assert_eq!(s.player(P1).life, if they == 1 { 15 } else { 20 });
    }
}

/// Snort: an empty hand can be discarded too, and still counts. "Flashback
/// {5}{R}": exiled afterwards.
#[test]
fn snort_counts_an_empty_hand_and_flashes_back() {
    let s = Scenario::new()
        .graveyard(P0, &[SNORT])
        .mana(P0, ManaType::Red, 6)
        .unknown_library(P0, 7)
        .unknown_library(P1, 7)
        .build();
    let snort = s.find_in_graveyard(P0, &SNORT).unwrap();
    assert!(cast_from(&s, P0, snort, vec![], Payment::from_pool()).is_err());
    let flashback = alternatively(AlternativeCost::Flashback, vec![]);
    let s = resolve_top(&cast_from(&s, P0, snort, vec![], flashback).unwrap());
    let s = option(&option(&s, P0, 0), P1, 1);
    assert_eq!(s.player(P1).hand.len(), 5);
    assert_eq!(s.player(P1).life, 15);
    exiled(&s, &SNORT);
}

/// Strago and Relm's ability resolved up to the offer to cast, with these
/// cards on top of the opponent's library.
fn sketch_and_lore(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[STRAGO_AND_RELM])
        .mana(P0, ManaType::Red, 3)
        .library(P1, library)
        .unknown_library(P1, 3)
        .unknown_library(P0, 3)
        .build();
    let targets = vec![Target::Player(P1)];
    let s = use_ability(&s, P0, &STRAGO_AND_RELM, "Sketch and Lore", targets).unwrap();
    resolve_top(&s)
}

/// Strago and Relm: "Target opponent exiles cards from the top of their
/// library until they exile an instant, sorcery, or creature card. You may
/// cast that card without paying its mana cost. If you cast a creature spell
/// this way, it gains haste and "At the beginning of the end step, sacrifice
/// this creature.""
#[test]
fn strago_and_relm_cast_a_creature_for_the_turn() {
    let s = sketch_and_lore(&[FOREST, SOL_RING, HILL_GIANT, SHOCK]);
    assert_eq!(s.exile.len(), 3, "and no more");
    let giant = exiled(&s, &HILL_GIANT);
    assert!(cast_from(&s, P0, exiled(&s, &SOL_RING), vec![], free()).is_err());
    // Declined: it stays exiled, and can't be cast later.
    let no = option(&s, P0, 0);
    assert_eq!(no.exile.len(), 3);
    assert!(cast_from(&no, P0, giant, vec![], free()).is_err());
    let s = resolve_stack(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = hit_unblocked(&s, giant);
    assert_eq!(s.player(P1).life, 17);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Strago and Relm: an instant or sorcery is cast too, as the ability
/// resolves. "Activate only as a sorcery."
#[test]
fn strago_and_relm_cast_a_sorcery() {
    let s = sketch_and_lore(&[LAVA_SPIKE]);
    let spike = exiled(&s, &LAVA_SPIKE);
    let s = cast_from(&s, P0, spike, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(resolve_stack(&s).player(P1).life, 17);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STRAGO_AND_RELM])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P1, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let targets = vec![Target::Player(P1)];
    assert!(use_ability(&s, P0, &STRAGO_AND_RELM, "Sketch and Lore", targets).is_err());
}

/// Strago and Relm: an Adventure cast isn't a creature spell: the creature
/// it later becomes isn't sacrificed.
#[test]
fn strago_and_relm_cast_an_adventure() {
    let s = sketch_and_lore(&[BONECRUSHER_GIANT_STOMP]);
    let card = exiled(&s, &BONECRUSHER_GIANT_STOMP);
    let stomp = GameAction::cast(P0, card)
        .targets(vec![Target::Player(P1)])
        .payment(free())
        .adventure(true)
        .build();
    let s = resolve_stack(&act(&s, stomp));
    assert_eq!(s.player(P1).life, 18);
    exiled(&s, &BONECRUSHER_GIANT_STOMP);
}

/// Summon: Esper Valigarmanda: "I — Exile an instant or sorcery card from
/// each graveyard."
fn valigarmanda_enters() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_ESPER_VALIGARMANDA])
        .battlefield(P0, &[MOUNTAIN; 5])
        .graveyard(P0, &[SHOCK, DIVINATION, BEAR_CUB])
        .graveyard(P1, &[LAVA_SPIKE, HILL_GIANT])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &SUMMON_ESPER_VALIGARMANDA,
        vec![],
        Payment::tap(&lands[..4]),
    );
    let s = resolve_top(&resolve_top(&s));
    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![cub],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    choose(&s, P0, vec![divination])
}

/// Summon: Esper Valigarmanda: "II, III, IV — Add {R} for each lore counter
/// on this Saga. You may cast an instant or sorcery card exiled with this
/// Saga, and mana of any type can be spent to cast that spell. Flying,
/// haste"
#[test]
fn summon_esper_valigarmanda_casts_the_exiled_cards() {
    let s = valigarmanda_enters();
    assert_eq!(s.exile.len(), 2, "one from each graveyard");
    let saga = bf(&s, P0, &SUMMON_ESPER_VALIGARMANDA);
    assert_eq!(pt(&s, saga), (3, 3));
    assert!(s.has_keyword(saga, Keyword::Flying) && s.has_keyword(saga, Keyword::Haste));
    // Chapter II: two red mana, and either card.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let spike = exiled(&s, &LAVA_SPIKE);
    let divination = exiled(&s, &DIVINATION);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.exile.len(), 2);
    // Divination ({2}{U}) for red mana.
    let s2 = choose(&s, P0, vec![divination]);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let paying = Payment {
        mana_sources: Payment::tap(&[mountain]).mana_sources,
        ..Payment::from_pool()
    };
    let hand = s2.player(P0).hand.len();
    let s2 = cast_from(&s2, P0, divination, vec![], paying).unwrap();
    let s2 = resolve_stack(&s2);
    assert_eq!(s2.player(P0).hand.len(), hand + 2);
    assert!(s2.find_in_graveyard(P0, &DIVINATION).is_some());
    // Chapter III: three, with one card left.
    let s3 = advance_until(&s2, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s3 = resolve_top(&s3);
    assert_eq!(s3.player(P0).mana_pool.total(), 3);
    let targets = vec![Target::Player(P1)];
    let s3 = cast_from(&s3, P0, spike, targets, Payment::from_pool()).unwrap();
    let s3 = resolve_stack(&s3);
    assert_eq!(s3.player(P1).life, 17);
    assert!(
        s3.find_in_graveyard(P1, &LAVA_SPIKE).is_some(),
        "its owner's"
    );
    // Chapter IV: four mana, nothing left to cast; then it's sacrificed.
    let s4 = advance_until(&s3, |s| s.turn.number == 7 && !s.stack.is_empty());
    let s4 = resolve_top(&s4);
    assert!(s4.pending.is_none());
    assert_eq!(s4.player(P0).mana_pool.total(), 4);
    assert!(
        s4.find_in_graveyard(P0, &SUMMON_ESPER_VALIGARMANDA)
            .is_some()
    );
}

/// Summon: Kujata: "I — Lightning — This creature deals 3 damage to each of
/// up to two target creatures. Trample, haste"
#[test]
fn summon_kujata_strikes_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_KUJATA])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let (giant, angel) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SERRA_ANGEL));
    let s = resolve_top(&cast(&s, P0, &SUMMON_KUJATA, vec![], Payment::from_pool()));
    let kujata = bf(&s, P0, &SUMMON_KUJATA);
    assert_eq!(pt(&s, kujata), (7, 5));
    assert!(s.has_keyword(kujata, Keyword::Trample) && s.has_keyword(kujata, Keyword::Haste));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant), obj(angel)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

/// A position in P0's draw step with a Saga about to get its counter
/// `chapter`.
fn before_chapter(saga: &OracleId, chapter: u32) -> Scenario {
    Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, std::slice::from_ref(saga))
        .counters(P0, saga, CounterKind::lore(), chapter - 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
}

/// Runs to the main phase, where the chapter ability triggers.
fn to_chapter(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::PrecombatMain)
}

/// Summon: Kujata: "II — Ice — Up to three target creatures can't block this
/// turn."
#[test]
fn summon_kujata_stops_blockers() {
    let s = before_chapter(&SUMMON_KUJATA, 2)
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, BEAR_CUB])
        .build();
    let (giant, angel) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SERRA_ANGEL));
    let cub = bf(&s, P1, &BEAR_CUB);
    let kujata = bf(&s, P0, &SUMMON_KUJATA);
    let s = choose_targets(&to_chapter(&s), P0, vec![obj(giant), obj(angel)]);
    let s = attack(&to_declare_attackers(&resolve_top(&s)), P0, &[kujata], P1);
    let s = to_declare_blockers(&s);
    for cant in [giant, angel] {
        assert!(try_declare_blocks(&s, P1, &[(cant, kujata)]).is_err());
    }
    assert!(try_declare_blocks(&s, P1, &[(cub, kujata)]).is_ok());
}

/// Summon: Kujata: "III — Fire — Discard a card, then draw two cards. When
/// you discard a card this way, this creature deals damage equal to that
/// card's mana value to each opponent."
#[test]
fn summon_kujata_burns_for_the_discarded_card() {
    let s = before_chapter(&SUMMON_KUJATA, 3)
        .hand(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let s = resolve_top(&to_chapter(&s));
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let burned = choose(&s, P0, vec![angel]);
    assert_eq!(burned.player(P0).hand.len(), 3);
    // Sacrificed already: its last chapter ability has left the stack.
    assert!(burned.find_in_graveyard(P0, &SUMMON_KUJATA).is_some());
    assert_eq!(resolve_stack(&burned).player(P1).life, 15);
    let land = resolve_stack(&choose(&s, P0, vec![forest]));
    assert_eq!(land.player(P1).life, 20, "mana value 0");
}

/// Summon: Kujata: with no card to discard, you still draw two.
#[test]
fn summon_kujata_with_an_empty_hand() {
    let s = resolve_top(&to_chapter(&before_chapter(&SUMMON_KUJATA, 3).build()));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).life, 20);
}

/// Ultimate Magic: Meteor, cast from hand: "deals 7 damage to each
/// creature", and that's all.
#[test]
fn ultimate_magic_meteor_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[ULTIMATE_MAGIC_METEOR])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, GIGANTOSAURUS, FOREST])
        .mana(P0, ManaType::Red, 6)
        .build();
    let saurus = bf(&s, P1, &GIGANTOSAURUS);
    let s = cast(&s, P0, &ULTIMATE_MAGIC_METEOR, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.object(saurus).unwrap().damage, 7);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Ultimate Magic: Meteor, foretold: "If this spell was cast from exile, for
/// each opponent, choose an artifact or land that player controls. Destroy
/// the chosen permanents."
#[test]
fn ultimate_magic_meteor_foretold() {
    let s = Scenario::new()
        .hand(P0, &[ULTIMATE_MAGIC_METEOR])
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[FOREST, SOL_RING, GLORIOUS_ANTHEM])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand(P0, &ULTIMATE_MAGIC_METEOR).unwrap();
    let foretell = GameAction::Foretell {
        player: P0,
        card,
        payment: Payment::tap(&lands[..2]),
    };
    let mut g = Game {
        s: act(&s, foretell),
    };
    let card = exiled(&g.s, &ULTIMATE_MAGIC_METEOR);
    g.advance_to(3, Step::PrecombatMain);
    let foretold = Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(&lands)
    };
    let s = resolve_top(&cast_from(&g.s, P0, card, vec![], foretold).unwrap());
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected your choice, got {:?}", s.pending);
    };
    let ring = bf(&s, P1, &SOL_RING);
    assert_eq!(candidates.len(), 2, "their artifact or land");
    assert!(candidates.contains(&ring));
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Umaro: "At the beginning of combat on your turn, choose one at random —
/// Other creatures you control get +3/+0 and gain trample until end of turn.
/// / Discard your hand, then draw four cards. / Umaro deals 5 damage to any
/// target." The mode is known once the ability is on the stack.
#[test]
fn umaro_does_one_of_three_things_at_random() {
    let mut seen = [0; 3];
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[UMARO_RAGING_YETI, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[FOREST])
            .unknown_library(P0, 5)
            .build();
        let umaro = bf(&s, P0, &UMARO_RAGING_YETI);
        let cub = bf(&s, P0, &BEAR_CUB);
        assert!(s.has_keyword(umaro, Keyword::Trample));
        let s = to_combat(&s);
        let aimed = matches!(s.pending, Some(Decision::TriggerTargets { .. }));
        let s = if aimed {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        if aimed {
            assert_eq!(s.player(P1).life, 15);
            seen[2] += 1;
        } else if s.player(P0).hand.len() == 4 {
            assert!(s.find_in_graveyard(P0, &FOREST).is_some());
            seen[1] += 1;
        } else {
            assert_eq!(pt(&s, cub), (5, 2));
            assert!(s.has_keyword(cub, Keyword::Trample));
            assert_eq!(pt(&s, umaro), (6, 6), "others");
            assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
            seen[0] += 1;
        }
    }
    assert!(seen.iter().all(|n| *n > 3), "{seen:?}");
}

/// Vincent: "Menace. Whenever one or more creatures you control deal combat
/// damage to a player, put a +1/+1 counter on Vincent. Chaos — Whenever
/// Vincent deals combat damage to an opponent, it deals that much damage to
/// each other opponent if Vincent's power is 7 or greater": nobody, with two
/// players.
#[test]
fn vincent_grows_once_and_has_no_other_opponent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VINCENT_VENGEFUL_ATONER, BEAR_CUB])
        .counters(P0, &VINCENT_VENGEFUL_ATONER, CounterKind::PlusOnePlusOne, 4)
        .build();
    let vincent = bf(&s, P0, &VINCENT_VENGEFUL_ATONER);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(vincent, Keyword::Menace));
    let hits = |attackers: &[ObjectId]| {
        let s = attack(&s, P0, attackers, P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        resolve_stack(&s)
    };
    let both = hits(&[vincent, cub]);
    assert_eq!(pt(&both, vincent), (8, 8), "once for the two of them");
    assert_eq!(both.player(P1).life, 11, "only the combat damage");
    assert_eq!(both.player(P0).life, 20);
    let another = hits(&[cub]);
    assert_eq!(pt(&another, vincent), (8, 8), "any creature you control");
}

/// Vivi's Persistence: "Create a 0/1 black Wizard creature token with
/// "Whenever you cast a noncreature spell, this token deals 1 damage to each
/// opponent.""
#[test]
fn vivis_persistence_makes_a_wizard() {
    let s = Scenario::new()
        .hand(P0, &[VIVIS_PERSISTENCE, SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIVIS_PERSISTENCE,
        vec![],
        Payment::from_pool(),
    ));
    let wizard = s.permanents_controlled_by(P0)[0];
    assert_eq!(pt(&s, wizard), (0, 1));
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1, "a creature spell");
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19, "before the spell resolves");
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// Vivi's Persistence: "Whenever your commander enters or attacks": nobody
/// has a commander here, so no creature brings it back.
#[test]
fn vivis_persistence_stays_in_the_graveyard_without_a_commander() {
    let s = Scenario::new()
        .graveyard(P0, &[VIVIS_PERSISTENCE])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SABIN_MASTER_MONK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
    let sabin = bf(&s, P0, &SABIN_MASTER_MONK);
    let s = attack(&to_declare_attackers(&s), P0, &[sabin], P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Yuffie on the stack's top as an enters trigger, over the opponent's
/// Bonesplitter, Sol Ring and Ornithopter.
fn yuffie_enters() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[YUFFIE_MATERIA_HUNTER, SHOCK, SHOCK])
        .battlefield(P0, &[LEONIN_SCIMITAR])
        .battlefield(P1, &[BONESPLITTER, SOL_RING, ORNITHOPTER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(&s, P0, &YUFFIE_MATERIA_HUNTER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    assert!(refused_targets(&s, vec![obj(thopter)]), "noncreature");
    s
}

/// Yuffie: "When Yuffie enters, gain control of target noncreature artifact
/// for as long as you control Yuffie. Then you may attach an Equipment you
/// control to Yuffie."
#[test]
fn yuffie_steals_an_equipment_and_puts_it_on() {
    let s = yuffie_enters();
    let yuffie = bf(&s, P0, &YUFFIE_MATERIA_HUNTER);
    let splitter = bf(&s, P1, &BONESPLITTER);
    let scimitar = bf(&s, P0, &LEONIN_SCIMITAR);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(splitter)]));
    assert_eq!(s.object(splitter).unwrap().controller, P0);
    // The one just gained, one you had, or none.
    let worn = choose(&s, P0, vec![splitter]);
    assert_eq!(pt(&worn, yuffie), (5, 3));
    assert_eq!(pt(&choose(&s, P0, vec![scimitar]), yuffie), (4, 4));
    assert_eq!(pt(&choose(&s, P0, vec![]), yuffie), (3, 3));
    // Yuffie gone, the artifact goes back.
    let mut s = worn;
    for _ in 0..2 {
        s = resolve_top(&cast(
            &s,
            P0,
            &SHOCK,
            vec![obj(yuffie)],
            Payment::from_pool(),
        ));
    }
    assert!(s.find_in_graveyard(P0, &YUFFIE_MATERIA_HUNTER).is_some());
    assert_eq!(s.object(splitter).unwrap().controller, P1);
}

/// Yuffie: any noncreature artifact, and another Equipment may still be
/// attached; if Yuffie is gone first, you gain nothing.
#[test]
fn yuffie_steals_a_ring_only_while_there() {
    let s = yuffie_enters();
    let yuffie = bf(&s, P0, &YUFFIE_MATERIA_HUNTER);
    let ring = bf(&s, P1, &SOL_RING);
    let s = choose_targets(&s, P0, vec![obj(ring)]);
    let resolved = resolve_top(&s);
    assert_eq!(resolved.object(ring).unwrap().controller, P0);
    let scimitar = bf(&s, P0, &LEONIN_SCIMITAR);
    assert_eq!(pt(&choose(&resolved, P0, vec![scimitar]), yuffie), (4, 4));
    let mut s = s;
    for _ in 0..2 {
        s = cast(&s, P0, &SHOCK, vec![obj(yuffie)], Payment::from_pool());
        s = resolve_top(&s);
    }
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.object(ring).unwrap().controller, P1);
}

/// Yuffie: "Ninjutsu {1}{R}": tapped and attacking, for an unblocked
/// attacker.
#[test]
fn yuffie_arrives_by_ninjutsu() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[YUFFIE_MATERIA_HUNTER])
        .battlefield(P1, &[SOL_RING])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let ninjutsu = |s: &GameState| {
        let card = s.find_in_hand(P0, &YUFFIE_MATERIA_HUNTER).unwrap();
        let i = ability_index(s, card, "Ninjutsu");
        let payment = Payment {
            additional: vec![AdditionalCost::Return(cub)],
            ..Payment::tap(&lands)
        };
        activate(s, P0, card, i, vec![], payment)
    };
    let s = attack(&s, P0, &[cub], P1);
    assert!(ninjutsu(&s).is_err(), "not unblocked yet");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let s = resolve_top(&ninjutsu(&s).unwrap());
    let ring = bf(&s, P1, &SOL_RING);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(ring)]));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
}

/// Summon: Esper Valigarmanda gone before its second chapter resolves: the
/// lore counters it last had, and the card it exiled may still be cast (rule
/// 608.2h).
#[test]
fn summon_esper_valigarmanda_gone_still_offers_the_cards() {
    let s = valigarmanda_enters();
    let saga = bf(&s, P0, &SUMMON_ESPER_VALIGARMANDA);
    let bolts = CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = Scenario::new().card_in_hand(P0, bolts).add_to(&s);
    let doom = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let s = cast_from(&s, P0, doom, vec![obj(saga)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.object(saga).is_none() || s.object(saga).unwrap().zone != Zone::Battlefield);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let spike = exiled(&s, &LAVA_SPIKE);
    let s = choose(&s, P0, vec![spike]);
    let targets = vec![Target::Player(P1)];
    let s = cast_from(&s, P0, spike, targets, Payment::from_pool()).unwrap();
    assert_eq!(resolve_stack(&s).player(P1).life, 17);
}

/// Yuffie under another player's control before her ability resolves: "you
/// won't gain control of the target noncreature artifact" (the ruling), but
/// an Equipment of yours may still be attached to her.
#[test]
fn yuffie_stolen_before_her_ability_resolves() {
    let steal = CardDefinition::instant(OracleId::new("test-steal"), "Test Steal", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    );
    let s = yuffie_enters();
    let yuffie = bf(&s, P0, &YUFFIE_MATERIA_HUNTER);
    let ring = bf(&s, P1, &SOL_RING);
    let s = choose_targets(&s, P0, vec![obj(ring)]);
    let s = Scenario::new().card_in_hand(P1, steal).add_to(&s);
    let steal = s.find_in_hand_named(P1, "Test Steal").unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast_from(&s, P1, steal, vec![obj(yuffie)], Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.object(yuffie).unwrap().controller, P1);
    assert_eq!(s.object(ring).unwrap().controller, P1);
    let scimitar = bf(&s, P0, &LEONIN_SCIMITAR);
    let s = choose(&s, P0, vec![scimitar]);
    assert_eq!(s.object(scimitar).unwrap().attached_to, Some(yuffie));
}

/// Vivi's Persistence, were every permanent a commander: "Whenever your
/// commander enters or attacks, you may pay {2}. If you do, return this card
/// from your graveyard to your hand."
#[test]
fn vivis_persistence_returns_with_a_commander() {
    let position = |mana| {
        let mut card = with_commanders(&VIVIS_PERSISTENCE);
        card.name = "Test Persistence".into();
        let s = Scenario::new()
            .card_in_graveyard(P0, card)
            .hand(P0, &[MEMNITE])
            .mana(P0, ManaType::Red, mana)
            .build();
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &MEMNITE,
            vec![],
            Payment::default(),
        )))
    };
    let s = position(2);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(
        (paid.player(P0).hand.len(), paid.player(P0).graveyard.len()),
        (1, 0)
    );
    let not = pay(&s, P0, None);
    assert_eq!(
        (not.player(P0).hand.len(), not.player(P0).graveyard.len()),
        (0, 1)
    );
}

/// Gogo: "attack this turn if able" is once: having attacked, neither must
/// attack in a second combat phase.
#[test]
fn gogo_and_its_model_attack_once() {
    let s = resolve_top(&gogo_mimics(&SERRA_ANGEL));
    let ids = [bf(&s, P0, &GOGO_MYSTERIOUS_MIME), bf(&s, P0, &SERRA_ANGEL)];
    let s = option(&s, P0, 1);
    let s = attack(&to_declare_attackers(&s), P0, &ids, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = plenty(Scenario::new().hand(P0, &[RELENTLESS_ASSAULT]), P0).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELENTLESS_ASSAULT,
        vec![],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
}

/// Snort: each player decides, in turn order, then the hands are discarded at
/// the same time (rules 101.4, 608.2e): P1 decides before seeing what P0
/// discarded.
#[test]
fn snort_hands_are_discarded_together() {
    let s = Scenario::new()
        .hand(P0, &[SNORT, FOREST])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 7)
        .unknown_library(P1, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &SNORT, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "not discarded yet");
}
