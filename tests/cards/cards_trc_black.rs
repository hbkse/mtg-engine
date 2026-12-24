//! Behaviour tests for the black Star Trek Commander (TRC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many +1/+1 counters are on it.
fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Rule 701.72: under P0's control, a Borg artifact creature with a +1/+1
/// counter and none of its other creature types.
fn assert_assimilated(s: &GameState, card: &OracleId, creature_type: &str) {
    let id = bf(s, P0, card);
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Borg") && !c.has_subtype(creature_type));
    assert_eq!(plus_ones(s, id), 1);
}

/// Assimilate the Wounded: "For each opponent, assimilate up to one target
/// creature card from that player's graveyard that was put there from the
/// battlefield this turn."
#[test]
fn assimilate_the_wounded_takes_a_creature_that_died() {
    let s = Scenario::new()
        .hand(P0, &[ASSIMILATE_THE_WOUNDED, WRATH_OF_GOD])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    let whistle = |targets| {
        try_cast(
            &s,
            P0,
            &ASSIMILATE_THE_WOUNDED,
            targets,
            Payment::from_pool(),
        )
    };
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let mine = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    assert!(whistle(vec![obj(giant)]).is_err(), "not this turn");
    assert!(whistle(vec![obj(mine)]).is_err(), "an opponent's");
    let taken = resolve_top(&whistle(vec![obj(angel)]).unwrap());
    assert_assimilated(&taken, &SERRA_ANGEL, "Angel");
    assert_eq!(pt(&taken, bf(&taken, P0, &SERRA_ANGEL)), (5, 5));
    let none = resolve_top(&whistle(vec![]).unwrap());
    assert!(none.permanents_controlled_by(P0).is_empty());
}

/// Assimilation Assessor: "When this creature enters, exile target
/// opponent's graveyard. Whenever this creature attacks, assimilate a
/// creature card exiled with it."
#[test]
fn assimilation_assessor_uses_what_it_exiled() {
    let s = Scenario::new()
        .hand(P0, &[ASSIMILATION_ASSESSOR])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[SERRA_ANGEL, DRYAD_ARBOR, SHOCK])
        .exile(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = cast(&s, P0, &ASSIMILATION_ASSESSOR, vec![], Payment::from_pool());
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_stack(&s);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.exile.len(), 4);
    let assessor = bf(&s, P0, &ASSIMILATION_ASSESSOR);
    let attack_on = |s: &GameState, turn: u32| {
        let s = advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::DeclareAttackers
        });
        resolve_top(&attack(&s, P0, &[assessor], P1))
    };
    let s = attack_on(&s, 3);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let shock = exiled(&s, &SHOCK);
    let angel = exiled(&s, &SERRA_ANGEL);
    for wrong in [vec![bears], vec![shock], vec![]] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: wrong,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&s, P0, vec![angel]);
    assert_assimilated(&s, &SERRA_ANGEL, "Angel");
    // The other: a Forest still, and no longer a Dryad.
    let s = attack_on(&s, 5);
    assert_assimilated(&s, &DRYAD_ARBOR, "Dryad");
    let arbor = s.characteristics(bf(&s, P0, &DRYAD_ARBOR)).unwrap();
    assert!(arbor.types.contains(&CardType::Land) && arbor.has_subtype("Forest"));
    // None left: nothing.
    let s = attack_on(&s, 7);
    assert!(s.pending.is_none());
    exiled(&s, &SHOCK);
}

/// Badgey: "Whenever Badgey becomes tapped, each opponent loses 1 life and
/// you gain 1 life."
#[test]
fn badgey_drains_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BADGEY_MALICIOUS_GLITCH, BEAR_CUB])
        .build();
    let badgey = bf(&s, P0, &BADGEY_MALICIOUS_GLITCH);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(attack(&s, P0, &[cub], P1).stack.is_empty());
    let s = resolve_stack(&attack(&s, P0, &[badgey], P1));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Battle of Wolf 359: "All nonartifact creatures get -X/-X until end of
/// turn, where X is the number of artifact creatures you control."
#[test]
fn battle_of_wolf_359_shrinks_nonartifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_OF_WOLF_359])
        .battlefield(P0, &[MEMNITE, ORNITHOPTER, SOL_RING, HILL_GIANT])
        .battlefield(P1, &[MEMNITE, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BATTLE_OF_WOLF_359,
        vec![],
        Payment::from_pool(),
    ));
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(pt(&s, giant), (1, 1), "two: not Sol Ring, not theirs");
    assert_eq!(pt(&s, angel), (2, 2));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(pt(&s, bf(&s, P0, &MEMNITE)), (1, 1));
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&next, angel), (4, 4));
}

/// Battle of Wolf 359: X counted once; with no artifact creature it's 0.
#[test]
fn battle_of_wolf_359_counts_once() {
    let position = |cards: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[BATTLE_OF_WOLF_359, MEMNITE])
            .battlefield(P0, cards)
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 5)
            .build();
        let s = cast(&s, P0, &BATTLE_OF_WOLF_359, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = resolve_top(&cast(&s, P0, &MEMNITE, vec![], Payment::from_pool()));
        pt(&s, bf(&s, P1, &HILL_GIANT))
    };
    assert_eq!(position(&[ORNITHOPTER]), (2, 2));
    assert_eq!(position(&[SOL_RING]), (3, 3));
}

/// Bio-Asset Allocator: "Artifact creatures you control have "Whenever this
/// creature attacks, each opponent loses 1 life and you gain 1 life."": it
/// too.
#[test]
fn bio_asset_allocator_drains_for_each_artifact_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BIO_ASSET_ALLOCATOR, MEMNITE, BEAR_CUB])
        .build();
    let allocator = bf(&s, P0, &BIO_ASSET_ALLOCATOR);
    let (memnite, cub) = (bf(&s, P0, &MEMNITE), bf(&s, P0, &BEAR_CUB));
    let s = attack(&s, P0, &[allocator, memnite, cub], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Bio-Asset Allocator: not for the opponent's artifact creatures.
#[test]
fn bio_asset_allocator_ignores_the_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BIO_ASSET_ALLOCATOR])
        .battlefield(P1, &[MEMNITE])
        .build();
    let memnite = bf(&s, P1, &MEMNITE);
    assert!(attack(&s, P1, &[memnite], P0).stack.is_empty());
}

/// Blood-Sport Champion: "Kicker {2}. Deathtouch. When this creature enters,
/// if it was kicked, other creatures you control gain deathtouch until end
/// of turn."
#[test]
fn blood_sport_champion_shares_deathtouch_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_SPORT_CHAMPION, MEMNITE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let enter = |payment| resolve_top(&cast(&s, P0, &BLOOD_SPORT_CHAMPION, vec![], payment));
    let plain = enter(Payment::from_pool());
    let champion = bf(&plain, P0, &BLOOD_SPORT_CHAMPION);
    assert!(plain.stack.is_empty());
    assert!(plain.has_keyword(champion, Keyword::Deathtouch));
    let kicked = enter(Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    });
    let s = resolve_top(&kicked);
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(!s.has_keyword(giant, Keyword::Deathtouch));
    // Those there as it resolves (rule 611.2c), this turn.
    let later = resolve_top(&cast(&s, P0, &MEMNITE, vec![], Payment::from_pool()));
    let memnite = bf(&later, P0, &MEMNITE);
    assert!(!later.has_keyword(memnite, Keyword::Deathtouch));
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!next.has_keyword(cub, Keyword::Deathtouch));
}

/// Borg Queen: "Artifact creatures you control get +2/+0. When Borg Queen
/// enters, assimilate target creature card from an opponent's graveyard."
#[test]
fn borg_queen_assimilates_and_leads() {
    let s = Scenario::new()
        .hand(P0, &[BORG_QUEEN_PERFECTION_MANIFEST])
        .battlefield(P0, &[MEMNITE, HILL_GIANT])
        .battlefield(P1, &[ORNITHOPTER])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = cast(
        &s,
        P0,
        &BORG_QUEEN_PERFECTION_MANIFEST,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    for (owner, wrong) in [(P0, BEAR_CUB), (P1, SHOCK)] {
        let card = s.find_in_graveyard(owner, &wrong).unwrap();
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(card)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_assimilated(&s, &GRIZZLY_BEARS, "Bear");
    let power = |p, c: &OracleId| pt(&s, bf(&s, p, c));
    assert_eq!(power(P0, &GRIZZLY_BEARS), (5, 3));
    assert_eq!(power(P0, &BORG_QUEEN_PERFECTION_MANIFEST), (3, 4));
    assert_eq!(power(P0, &MEMNITE), (3, 1));
    assert_eq!(power(P0, &HILL_GIANT), (3, 3));
    assert_eq!(power(P1, &ORNITHOPTER), (0, 2));
}

/// Ceti Eel: "When this creature enters, mill two cards, then put a +1/+1
/// counter on this creature for each artifact and/or creature card in your
/// graveyard": the milled ones too, an artifact creature once.
#[test]
fn ceti_eel_counts_artifacts_and_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CETI_EEL])
        .graveyard(P0, &[SOL_RING, SHOCK])
        .graveyard(P1, &[BEAR_CUB])
        .library(P0, &[ORNITHOPTER, FOREST, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast(&s, P0, &CETI_EEL, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(pt(&s, bf(&s, P0, &CETI_EEL)), (4, 4));
}

/// Extraction Integrant: "Artifact creatures you control have menace and
/// "Whenever a creature blocks this creature, that creature gets -1/-1 until
/// end of turn."": once for each blocker.
#[test]
fn extraction_integrant_shrinks_each_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EXTRACTION_INTEGRANT, WURMCOIL_ENGINE, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, MEMNITE])
        .build();
    let integrant = bf(&s, P0, &EXTRACTION_INTEGRANT);
    let (engine, cub) = (bf(&s, P0, &WURMCOIL_ENGINE), bf(&s, P0, &BEAR_CUB));
    let (giant, angel) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SERRA_ANGEL));
    let memnite = bf(&s, P1, &MEMNITE);
    assert!(s.has_keyword(integrant, Keyword::Menace), "itself too");
    assert!(s.has_keyword(engine, Keyword::Menace));
    assert!(!s.has_keyword(cub, Keyword::Menace));
    assert!(!s.has_keyword(memnite, Keyword::Menace), "not theirs");
    let s = to_declare_blockers(&attack(&s, P0, &[engine, cub], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, engine)]).is_err());
    let blocks = [(giant, engine), (angel, engine), (memnite, cub)];
    let s = try_declare_blocks(&s, P1, &blocks).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!((pt(&s, giant), pt(&s, angel)), ((2, 2), (3, 3)));
    assert_eq!(pt(&s, memnite), (1, 1), "it blocked a nonartifact");
}

/// Kurn, attacking a player and/or their planeswalker.
fn kurn_attacks(at: &[bool]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KURN_SON_OF_MOGH, BEAR_CUB])
        .battlefield(P1, &[CHANDRA_NALAAR])
        .unknown_library(P0, 5)
        .build();
    let chandra = bf(&s, P1, &CHANDRA_NALAAR);
    let attackers = [bf(&s, P0, &KURN_SON_OF_MOGH), bf(&s, P0, &BEAR_CUB)];
    let declared = attackers
        .iter()
        .zip(at)
        .map(|(attacker, player)| AttackDeclaration {
            attacker: *attacker,
            target: if *player {
                AttackTarget::Player(P1)
            } else {
                AttackTarget::Planeswalker(chandra)
            },
        })
        .collect();
    let s = act(&s, GameAction::declare_attackers(P0, declared).build());
    assert_eq!(s.stack.len(), 1);
    resolve_stack(&s)
}

/// Kurn: "Deathtouch. Battlefront — Whenever Kurn attacks, you draw X cards
/// and lose X life, where X is the number of opponents you attacked this
/// turn": not one whose planeswalker alone was attacked.
#[test]
fn kurn_counts_the_opponents_attacked() {
    for (at, x) in [
        (&[true][..], 1),
        (&[false][..], 0),
        (&[false, true][..], 1),
        (&[true, true][..], 1),
    ] {
        let s = kurn_attacks(at);
        assert_eq!(s.player(P0).hand.len(), x, "{at:?}");
        assert_eq!(s.player(P0).life, 20 - x as i32);
        assert_eq!(s.player(P1).life, 20);
    }
    let s = kurn_attacks(&[true]);
    assert!(s.has_keyword(bf(&s, P0, &KURN_SON_OF_MOGH), Keyword::Deathtouch));
}

/// Reclamation Specialist: "{1}, Sacrifice an artifact creature: Draw a
/// card": itself too.
#[test]
fn reclamation_specialist_sacrifices_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RECLAMATION_SPECIALIST, MEMNITE, SOL_RING, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 2)
        .build();
    let specialist = bf(&s, P0, &RECLAMATION_SPECIALIST);
    let i = ability_index(&s, specialist, "Draw a card");
    let paying = |id| Payment {
        additional: sacrificing(id).additional,
        ..Payment::from_pool()
    };
    for card in [RECLAMATION_SPECIALIST, MEMNITE] {
        let food = bf(&s, P0, &card);
        let s = activate(&s, P0, specialist, i, vec![], paying(food)).unwrap();
        assert!(s.find_in_graveyard(P0, &card).is_some());
        assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
    }
    for card in [SOL_RING, BEAR_CUB] {
        let food = bf(&s, P0, &card);
        assert!(activate(&s, P0, specialist, i, vec![], paying(food)).is_err());
    }
}

/// The Promise of Kahless resolving, with these permanents.
fn promise_of_kahless(permanents: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[THE_PROMISE_OF_KAHLESS])
        .battlefield(P0, permanents)
        .graveyard(P0, &[VOQ_TORCHBEARER, ELVISH_WARRIOR, HILL_GIANT, SHOCK])
        .graveyard(P1, &[ELVISH_WARRIOR])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &THE_PROMISE_OF_KAHLESS,
        vec![],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

/// The Promise of Kahless: "You may sacrifice a Klingon or Warrior. If you
/// do, return all other Klingon and Warrior creature cards from your
/// graveyard to the battlefield."
#[test]
fn the_promise_of_kahless_returns_the_others() {
    let s = promise_of_kahless(&[KURN_SON_OF_MOGH, BEAR_CUB]);
    let kurn = bf(&s, P0, &KURN_SON_OF_MOGH);
    let cub = bf(&s, P0, &BEAR_CUB);
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![cub],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let no = choose(&s, P0, vec![]);
    assert_eq!(no.permanents_controlled_by(P0).len(), 2);
    let mut s = choose(&s, P0, vec![kurn]);
    // Voq comes back with them: himself, not a copy.
    if s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &KURN_SON_OF_MOGH).is_some());
    assert!(s.find_on_battlefield(P0, &VOQ_TORCHBEARER).is_some());
    assert_eq!(s.find_all_on_battlefield(P0, &ELVISH_WARRIOR).len(), 1);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &ELVISH_WARRIOR).is_some());
}

/// The Promise of Kahless: a Warrior that isn't a Klingon will do; without
/// either, nothing returns.
#[test]
fn the_promise_of_kahless_takes_a_warrior_and_needs_one() {
    let s = promise_of_kahless(&[ELVISH_WARRIOR]);
    let warrior = bf(&s, P0, &ELVISH_WARRIOR);
    let mut s = choose(&s, P0, vec![warrior]);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    assert_eq!(s.find_all_on_battlefield(P0, &ELVISH_WARRIOR).len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 4, "with the spell");
    let s = promise_of_kahless(&[BEAR_CUB]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Voq entering, asked what to copy.
fn voq_enters() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[VOQ_TORCHBEARER])
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .graveyard(P1, &[FERAL_HYDRA, CETI_EEL])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[MEMNITE, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast(&s, P0, &VOQ_TORCHBEARER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.pending.is_some());
    s
}

/// Voq: "Menace. ChoH'a' — You may have Voq enter as a copy of a creature
/// card in a graveyard, except he's a Klingon Spy in addition to his other
/// types and has menace."
#[test]
fn voq_enters_as_a_copy_of_a_creature_card() {
    let s = voq_enters();
    let copying = |owner, card: &OracleId| {
        let id = s.find_in_graveyard(owner, card).unwrap();
        let s = choose(&s, P0, vec![id]);
        let voq = s.permanents_controlled_by(P0)[0];
        (s, voq)
    };
    let (angel, voq) = copying(P0, &SERRA_ANGEL);
    let c = angel.characteristics(voq).unwrap();
    assert_eq!(c.name, "Serra Angel");
    for subtype in ["Angel", "Klingon", "Spy"] {
        assert!(c.has_subtype(subtype));
    }
    assert_eq!(pt(&angel, voq), (4, 4));
    for keyword in [Keyword::Flying, Keyword::Vigilance, Keyword::Menace] {
        assert!(angel.has_keyword(voq, keyword));
    }
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert!(angel.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    // An opponent's graveyard too; the card's own enters ability works.
    let (eel, voq) = copying(P1, &CETI_EEL);
    let eel = resolve_stack(&eel);
    assert_eq!(pt(&eel, voq), (4, 4), "Serra Angel and Memnite");
    // {X} is 0.
    let hydra = s.find_in_graveyard(P1, &FERAL_HYDRA).unwrap();
    let hydra = choose(&s, P0, vec![hydra]);
    assert!(hydra.find_in_graveyard(P0, &VOQ_TORCHBEARER).is_some());
}

/// Voq as himself; and only a creature card in a graveyard may be copied.
#[test]
fn voq_may_enter_as_himself() {
    let s = voq_enters();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    for wrong in [shock, bf(&s, P1, &HILL_GIANT)] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![wrong],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&s, P0, vec![]);
    let voq = bf(&s, P0, &VOQ_TORCHBEARER);
    assert_eq!(pt(&s, voq), (4, 3));
    assert!(s.has_keyword(voq, Keyword::Menace));
}

/// Its ruling: a copy of a kicked Blood-Sport Champion is kicked.
#[test]
fn blood_sport_champion_copied_is_kicked() {
    let copy = CardDefinition::instant(OracleId::new("copy"), "Copy", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::copy_spell(0),
    );
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BLOOD_SPORT_CHAMPION])
        .card_in_hand(P0, copy)
        .build();
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &BLOOD_SPORT_CHAMPION, vec![], kicked);
    let spell = vec![obj(s.stack[0].source_object())];
    let copy = OracleId::new("copy");
    let s = resolve_top(&cast(&s, P0, &copy, spell, Payment::default()));
    // The copy, then its trigger; the original waits.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.stack.len(), 1);
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Deathtouch));
}

/// Assimilation Assessor's attack trigger finds what it exiled though it's
/// gone (rule 608.2h).
#[test]
fn assimilation_assessor_gone_still_assimilates() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[ASSIMILATION_ASSESSOR, MURDER])
        .graveyard(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = cast(&s, P0, &ASSIMILATION_ASSESSOR, vec![], Payment::from_pool());
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_stack(&s);
    let assessor = bf(&s, P0, &ASSIMILATION_ASSESSOR);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::DeclareAttackers
    });
    let s = attack(&s, P0, &[assessor], P1);
    let swamps = Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![obj(assessor)], swamps));
    assert!(s.object(assessor).is_none());
    assert_assimilated(&s, &SERRA_ANGEL, "Angel");
}
