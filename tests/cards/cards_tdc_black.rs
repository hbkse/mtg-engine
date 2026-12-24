//! Behaviour tests for the black Tarkir: Dragonstorm Commander (TDC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The permanents `player` controls with this name ("Goblin Token").
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_one() -> CounterKind {
    CounterKind::PlusOnePlusOne
}

/// A free instant: "Exile target card from a graveyard."
fn grave_robber() -> CardDefinition {
    CardDefinition::instant(robber(), "Test Robber", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    )
}

fn robber() -> OracleId {
    OracleId::new("test-tdc-black-robber")
}

// ----- Afterlife from the Loam ------------------------------------------------

/// Afterlife from the Loam: up to one creature card from each graveyard,
/// under your control, Zombies too.
#[test]
fn afterlife_from_the_loam_takes_one_from_each_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[AFTERLIFE_FROM_THE_LOAM])
        .graveyard(P0, &[GRIZZLY_BEARS, CRAW_WURM])
        .graveyard(P1, &[HILL_GIANT, SHOCK])
        .build();
    let bears = obj(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let wurm = obj(s.find_in_graveyard(P0, &CRAW_WURM).unwrap());
    let giant = obj(s.find_in_graveyard(P1, &HILL_GIANT).unwrap());
    let shock = obj(s.find_in_graveyard(P1, &SHOCK).unwrap());
    let cast_with = |targets| {
        try_cast(
            &s,
            P0,
            &AFTERLIFE_FROM_THE_LOAM,
            targets,
            Payment::from_pool(),
        )
    };
    assert!(
        cast_with(vec![bears, wurm]).is_err(),
        "one of each player's"
    );
    assert!(cast_with(vec![bears, shock]).is_err());
    let both = resolve_top(&cast_with(vec![bears, giant]).unwrap());
    for (card, subtype) in [(GRIZZLY_BEARS, "Bear"), (HILL_GIANT, "Giant")] {
        let c = both.characteristics(bf(&both, P0, &card)).unwrap();
        assert!(c.has_subtype("Zombie") && c.has_subtype(subtype));
    }
    let theirs = resolve_top(&cast_with(vec![Target::Unchosen, giant]).unwrap());
    assert!(theirs.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(theirs.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(cast_with(vec![]).is_ok());
}

/// Delve: cards exiled from the graveyard pay for its generic mana.
#[test]
fn afterlife_from_the_loam_delves() {
    let s = Scenario::new()
        .hand(P0, &[AFTERLIFE_FROM_THE_LOAM])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK, SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let shocks: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|c| *c != bears)
        .collect();
    let payment = Payment {
        additional: vec![AdditionalCost::Delve(shocks)],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &AFTERLIFE_FROM_THE_LOAM, vec![obj(bears)], payment);
    assert_eq!(s.exile.len(), 5);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Bone Devourer ----------------------------------------------------------

/// Bone Devourer enters with a +1/+1 counter for each creature that died
/// this turn, and its last counters are cards and life as it dies.
#[test]
fn bone_devourer_counts_the_dead() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BONE_DEVOURER, SHOCK, SHOCK, MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &SHOCK, vec![obj(bears[0])]);
    let s = play(&s, P0, &SHOCK, vec![obj(bears[1])]);
    let s = play(&s, P0, &BONE_DEVOURER, vec![]);
    let devourer = bf(&s, P0, &BONE_DEVOURER);
    assert_eq!(pt(&s, devourer), (4, 4));
    let s = play(&s, P0, &MURDER, vec![obj(devourer)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Ruling: put to 0 toughness by -1/-1 counters, X is the +1/+1 counters it
/// had as they were put on it.
#[test]
fn bone_devourer_keeps_its_counters_under_minus_one_counters() {
    let blight = OracleId::new("test-tdc-black-blight");
    let spell = CardDefinition::instant(blight.clone(), "Test Blight", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(5),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BONE_DEVOURER])
        .counters(P0, &BONE_DEVOURER, plus_one(), 3)
        .card_in_hand(P0, spell)
        .unknown_library(P0, 5)
        .build();
    let devourer = bf(&s, P0, &BONE_DEVOURER);
    let s = cast(&s, P0, &blight, vec![obj(devourer)], Payment::default());
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &BONE_DEVOURER).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
}

// ----- Jaws of Defeat ---------------------------------------------------------

/// Jaws of Defeat: the difference between power and toughness, whichever is
/// greater; as the creature last existed if it's gone.
#[test]
fn jaws_of_defeat_drains_the_difference() {
    for (card, lost) in [(CRAW_WURM, 2), (HILL_GIANT, 0), (WALL_OF_STONE, 8)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[JAWS_OF_DEFEAT])
            .hand(P0, std::slice::from_ref(&card))
            .hand(P0, &[MURDER])
            .build();
        let s = play(&s, P0, &card, vec![]);
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        let resolved = resolve_top(&s);
        assert_eq!(resolved.player(P1).life, 20 - lost);
        assert_eq!(resolved.player(P0).life, 20);
        let it = obj(bf(&s, P0, &card));
        let s = resolve_top(&play(&s, P0, &MURDER, vec![it]));
        assert_eq!(s.player(P1).life, 20 - lost);
    }
}

/// Rule 107.1b: a power below 0 is used as it is.
#[test]
fn jaws_of_defeat_counts_from_a_negative_power() {
    let id = OracleId::new("test-tdc-black-frail");
    let s = Scenario::new()
        .battlefield(P0, &[JAWS_OF_DEFEAT])
        .card_in_hand(
            P0,
            CardDefinition::creature(id.clone(), "Test Frail", "{0}", &["Bear"], -1, 3),
        )
        .build();
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::default()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(resolve_top(&s).player(P1).life, 16);
}

// ----- Teval's Judgment -------------------------------------------------------

/// Teval's Judgment: each mode once a turn, whoever makes the cards leave;
/// a fourth time there's nothing to choose. Cards leaving an opponent's
/// graveyard don't count.
#[test]
fn tevals_judgment_offers_each_mode_once() {
    let s = Scenario::new()
        .battlefield(P0, &[TEVALS_JUDGMENT])
        .graveyard(P0, &[SHOCK, SHOCK, SHOCK, SHOCK])
        .graveyard(P1, &[SHOCK])
        .card_in_hand(P0, grave_robber())
        .card_in_hand(P0, grave_robber())
        .card_in_hand(P0, grave_robber())
        .card_in_hand(P0, grave_robber())
        .card_in_hand(P0, grave_robber())
        .library(P0, &[FOREST, FOREST])
        .build();
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let rob = |s: &GameState, card| {
        resolve_top(&cast(s, P0, &robber(), vec![obj(card)], Payment::default()))
    };
    let available = |s: &GameState| match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected a mode choice, got {other:?}"),
    };
    let s = rob(&s, theirs);
    assert!(s.pending.is_none() && s.stack.is_empty());
    let mut s = s;
    for (mode, left) in [(1, vec![0, 1, 2]), (2, vec![0, 2]), (0, vec![0])] {
        let card = s.find_in_graveyard(P0, &SHOCK).unwrap();
        s = rob(&s, card);
        if s.pending.is_some() {
            assert_eq!(available(&s), left);
            s = option(&s, P0, mode);
        } else {
            assert_eq!(left.len(), 1);
        }
        s = resolve_top(&s);
    }
    assert_eq!(named(&s, P0, "Treasure Token").len(), 1);
    assert_eq!(named(&s, P0, "Zombie Druid Token").len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
    let card = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = rob(&s, card);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Tip the Scales ---------------------------------------------------------

/// Tip the Scales: you choose the creature as it resolves; when you do, all
/// creatures get -X/-X for its toughness. Without a creature, nothing.
#[test]
fn tip_the_scales_shrinks_everything_by_the_sacrificed_toughness() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TIP_THE_SCALES])
        .battlefield(P0, &[HILL_GIANT, CRAW_WURM])
        .battlefield(P1, &[GRIZZLY_BEARS, SHIVAN_DRAGON])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let wurm = bf(&s, P0, &CRAW_WURM);
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let s = play(&s, P0, &TIP_THE_SCALES, vec![]);
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.stack.len(), 1, "a reflexive trigger players can answer");
    assert_eq!(pt(&s, wurm), (6, 4));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, wurm), (3, 1));
    assert_eq!(pt(&s, dragon), (2, 2));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TIP_THE_SCALES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &TIP_THE_SCALES, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Welcome the Dead -------------------------------------------------------

/// Welcome the Dead: tapped Zombie Druids for the cards put into your
/// graveyard from hand (its own discard too) or library this turn, not for
/// spells that resolved or an opponent's cards.
#[test]
fn welcome_the_dead_counts_cards_from_hand_and_library() {
    let mill = OracleId::new("test-tdc-black-mill");
    let spell = CardDefinition::sorcery(mill.clone(), "Test Mill", "{0}").spell(
        vec![],
        Effect::Mill {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(2),
        },
    );
    for milled in [false, true] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[WELCOME_THE_DEAD, FOREST])
            .card_in_hand(P0, spell.clone())
            .library(P0, &[SHOCK, SHOCK, SHOCK, SHOCK, SHOCK])
            .library(P1, &[SHOCK, SHOCK, SHOCK])
            .build();
        let s = if milled {
            resolve_top(&cast(&s, P0, &mill, vec![], Payment::default()))
        } else {
            s
        };
        let s = play(&s, P0, &WELCOME_THE_DEAD, vec![]);
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = choose(&s, P0, vec![forest]);
        let zombies = named(&s, P0, "Zombie Druid Token");
        assert_eq!(zombies.len(), if milled { 3 } else { 1 });
        assert!(zombies.iter().all(|z| s.object(*z).unwrap().tapped));
        assert_eq!(s.player(P0).life, 18);
    }
}

#[test]
fn welcome_the_dead_has_flashback() {
    let s = Scenario::new()
        .graveyard(P0, &[WELCOME_THE_DEAD])
        .library(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Black, 6)
        .build();
    let card = s.find_in_graveyard(P0, &WELCOME_THE_DEAD).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(named(&s, P0, "Zombie Druid Token").len(), 1);
    exiled(&s, &WELCOME_THE_DEAD);
    assert!(s.player(P0).mana_pool.is_empty());
}

// ----- Will of the Abzan ------------------------------------------------------

/// Will of the Abzan: the targeted opponent sacrifices a creature of their
/// greatest power, their choice among ties, and loses 3 life; or your
/// creature card comes back.
#[test]
fn will_of_the_abzan_takes_the_strongest_or_returns_yours() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WILL_OF_THE_ABZAN])
        .battlefield(P0, &[SHIVAN_DRAGON])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, GRAY_OGRE])
        .graveyard(P0, &[CRAW_WURM])
        .build();
    let with_mode = |mode, targets| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &WILL_OF_THE_ABZAN,
            targets,
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let taken = with_mode(0, vec![Target::Player(P1)]);
    assert!(taken.pending.is_none(), "only the Hill Giant");
    assert!(taken.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(taken.creatures_controlled_by(P1).len(), 2);
    assert_eq!(taken.player(P1).life, 17);
    assert!(taken.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    let nobody = with_mode(0, vec![]);
    assert_eq!(nobody.creatures_controlled_by(P1).len(), 3);
    assert_eq!(nobody.player(P1).life, 20);
    let wurm = obj(s.find_in_graveyard(P0, &CRAW_WURM).unwrap());
    let back = with_mode(1, vec![wurm]);
    assert!(back.find_on_battlefield(P0, &CRAW_WURM).is_some());
    let card = s.find_in_hand(P0, &WILL_OF_THE_ABZAN).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1])
                .targets(vec![Target::Player(P1), wurm])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "no commander"
    );
}

/// An opponent with no creatures still loses 3 life.
#[test]
fn will_of_the_abzan_costs_life_without_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WILL_OF_THE_ABZAN])
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &WILL_OF_THE_ABZAN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P1).life, 17);
}

// ----- Within Range -----------------------------------------------------------

#[test]
fn within_range_enters_with_two_warriors() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WITHIN_RANGE])
        .build();
    let s = resolve_top(&play(&s, P0, &WITHIN_RANGE, vec![]));
    assert_eq!(named(&s, P0, "Warrior Token").len(), 2);
}

/// Within Range: life for each creature attacking the player, not for one
/// attacking their planeswalker.
#[test]
fn within_range_counts_creatures_attacking_the_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WITHIN_RANGE, GRIZZLY_BEARS, HILL_GIANT, CRAW_WURM])
        .battlefield(P1, &[CHANDRA_NALAAR])
        .build();
    let chandra = bf(&s, P1, &CHANDRA_NALAAR);
    let declare = [
        (GRIZZLY_BEARS, AttackTarget::Player(P1)),
        (HILL_GIANT, AttackTarget::Player(P1)),
        (CRAW_WURM, AttackTarget::Planeswalker(chandra)),
    ]
    .into_iter()
    .map(|(card, target)| AttackDeclaration {
        attacker: bf(&s, P0, &card),
        target,
    })
    .collect();
    let s = act(&s, GameAction::declare_attackers(P0, declare).build());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}
