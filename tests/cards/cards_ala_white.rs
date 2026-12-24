//! Behaviour tests for the white Shards of Alara (ALA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Answers pending trigger-target / yes-no / payment decisions (targets as
/// given, "yes" pays and accepts) and resolves the stack.
fn run(s: &GameState, targets: Vec<Target>, yes: bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..12 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, targets.clone()),
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, yes.then(Payment::from_pool)),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => option(&s, P0, usize::from(yes)),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

fn attackers(attackers: &[OracleId], extra: &[OracleId]) -> (GameState, Vec<ObjectId>) {
    let mut all = attackers.to_vec();
    all.extend_from_slice(extra);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &all)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ids = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    (s, ids)
}

/// Exalted (rule 702.83a): a creature attacking alone gets +1/+1 for each
/// exalted ability you control (its own included); two attackers get
/// nothing.
#[test]
fn exalted_triggers_only_for_a_lone_attacker() {
    let (s, ids) = attackers(
        &[AKRASAN_SQUIRE],
        &[SIGILED_PALADIN, SIGHTED_CASTE_SORCERER],
    );
    let squire = ids[0];
    let s = settle(&attack(&s, P0, &[squire], P1));
    assert_eq!((s.power(squire), s.toughness(squire)), (Some(4), Some(4)));
    let (s, ids) = attackers(
        &[AKRASAN_SQUIRE, SIGILED_PALADIN],
        &[SIGHTED_CASTE_SORCERER],
    );
    let s = settle(&attack(&s, P0, &ids, P1));
    assert_eq!((s.power(ids[0]), s.toughness(ids[0])), (Some(1), Some(1)));
    assert_eq!((s.power(ids[1]), s.toughness(ids[1])), (Some(2), Some(2)));
    assert!(s.stack.is_empty());
}

/// Sigiled Paladin has first strike; Sighted-Caste Sorcerer's {U} gives
/// itself shroud.
#[test]
fn paladin_first_strike_and_sorcerer_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGILED_PALADIN, SIGHTED_CASTE_SORCERER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let paladin = bf(&s, P0, &SIGILED_PALADIN);
    assert!(s.has_keyword(paladin, Keyword::FirstStrike));
    let sorcerer = bf(&s, P0, &SIGHTED_CASTE_SORCERER);
    let i = ability_index(&s, sorcerer, "shroud");
    let s = settle(&activate(&s, P0, sorcerer, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(sorcerer, Keyword::Shroud));
}

/// Battlegrace Angel: the lone attacker (any creature you control) gains
/// lifelink, besides the exalted bonus; two attackers don't.
#[test]
fn battlegrace_angel_gives_a_lone_attacker_lifelink() {
    let (s, ids) = attackers(&[GRIZZLY_BEARS], &[BATTLEGRACE_ANGEL]);
    let bears = ids[0];
    let s = settle(&attack(&s, P0, &[bears], P1));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert_eq!(s.power(bears), Some(3));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    let (s, ids) = attackers(&[GRIZZLY_BEARS, HILL_GIANT], &[BATTLEGRACE_ANGEL]);
    let s = settle(&attack(&s, P0, &ids, P1));
    assert!(!s.has_keyword(ids[0], Keyword::Lifelink));
}

/// Angel's Herald: sacrifice three different creatures (green, white and
/// blue) to fetch Empyrial Archangel onto the battlefield; one
/// multicolored creature can't be all three, but the Herald itself may be
/// one of them.
#[test]
fn angels_herald_needs_three_different_creatures() {
    let setup = |cards: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, cards)
            .library(P0, &[EMPYRIAL_ARCHANGEL])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = setup(&[ANGELS_HERALD, LLANOWAR_ELVES, CLOUDHEATH_DRAKE]);
    let herald = bf(&s, P0, &ANGELS_HERALD);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let drake = bf(&s, P0, &CLOUDHEATH_DRAKE);
    let pay = |a: ObjectId, b: ObjectId, c: ObjectId| Payment {
        additional: vec![
            AdditionalCost::Sacrifice(a),
            AdditionalCost::Sacrifice(b),
            AdditionalCost::Sacrifice(c),
        ],
        ..Payment::from_pool()
    };
    // Green (Elves), white (the Herald itself), blue (the Drake).
    let ok = run(
        &activate(&s, P0, herald, 0, vec![], pay(elves, herald, drake)).unwrap(),
        vec![],
        true,
    );
    assert_eq!(named(&ok, "Empyrial Archangel").len(), 1);
    // Two creatures of the right colors only: refused.
    let two = setup(&[ANGELS_HERALD, LLANOWAR_ELVES]);
    let herald = bf(&two, P0, &ANGELS_HERALD);
    let elves = bf(&two, P0, &LLANOWAR_ELVES);
    assert!(activate(&two, P0, herald, 0, vec![], pay(elves, herald, herald)).is_err());
}

/// Angelsong: prevents all combat damage this turn (creatures that arrive
/// later too); cycling {2}.
#[test]
fn angelsong_prevents_combat_damage_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ANGELSONG])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELSONG, vec![], Payment::from_pool()));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = settle(&attack(&s, P0, &[bears], P1));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
    let s = Scenario::new()
        .hand(P0, &[ANGELSONG])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &ANGELSONG).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Bant Battlemage: {G},{T}: trample; {U},{T}: flying (any creature).
#[test]
fn bant_battlemage_grants_trample_or_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BANT_BATTLEMAGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mage = bf(&s, P0, &BANT_BATTLEMAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let trample = ability_index(&s, mage, "trample");
    let s = settle(
        &activate(
            &s,
            P0,
            mage,
            trample,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Flying));
    // It tapped: no second use this turn.
    let flying = ability_index(&s, mage, "flying");
    assert!(
        activate(
            &s,
            P0,
            mage,
            flying,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Cradle of Vitality: when you gain life you may pay {1}{W}: that many
/// +1/+1 counters on a target creature (one trigger per life-gain event);
/// declining pays nothing.
#[test]
fn cradle_of_vitality_pays_for_counters() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[CRADLE_OF_VITALITY, HILL_GIANT])
            .hand(P0, &[SOULS_GRACE])
            .mana(P0, ManaType::White, 3)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let giant = bf(&s, P0, &HILL_GIANT);
        let s = cast(
            &s,
            P0,
            &SOULS_GRACE,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = run(&s, vec![Target::Object(giant)], pays);
        assert_eq!(s.player(P0).life, 23);
        let counters = s
            .object(giant)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne);
        assert_eq!(counters, if pays { 3 } else { 0 });
        assert_eq!(s.player(P0).mana_pool.total(), if pays { 0 } else { 2 });
    }
}

/// Dispeller's Capsule: destroys target artifact or enchantment (not a
/// creature), costing {2}{W} and the Capsule itself.
#[test]
fn dispellers_capsule_destroys_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[DISPELLERS_CAPSULE, GRIZZLY_BEARS])
        .battlefield(P1, &[MARBLE_CHALICE, CRUSADE])
        .mana(P0, ManaType::White, 3)
        .build();
    let capsule = bf(&s, P0, &DISPELLERS_CAPSULE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        activate(
            &s,
            P0,
            capsule,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    for card in [MARBLE_CHALICE, CRUSADE] {
        let target = bf(&s, P1, &card);
        let t = settle(
            &activate(
                &s,
                P0,
                capsule,
                0,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(t.find_in_graveyard(P1, &card).is_some());
        assert!(t.find_in_graveyard(P0, &DISPELLERS_CAPSULE).is_some());
    }
}

/// Elspeth, Knight-Errant: +1 Soldier; +1 +3/+3 and flying; -8 emblem
/// giving your artifacts, creatures, enchantments and lands indestructible.
#[test]
fn elspeth_knight_errant_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_KNIGHT_ERRANT, GRIZZLY_BEARS])
        .build();
    let elspeth = bf(&s, P0, &ELSPETH_KNIGHT_ERRANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let loyalty = |s: &GameState| s.object(elspeth).unwrap().counter(&CounterKind::Loyalty);
    let t = settle(&activate(&s, P0, elspeth, 0, vec![], Payment::default()).unwrap());
    assert_eq!(named(&t, "Soldier Token").len(), 1);
    assert_eq!(loyalty(&t), 5);
    let t = settle(
        &activate(
            &s,
            P0,
            elspeth,
            1,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(5), Some(5)));
    assert!(t.has_keyword(bears, Keyword::Flying));
    // The emblem needs eight loyalty.
    assert!(activate(&s, P0, elspeth, 2, vec![], Payment::default()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_KNIGHT_ERRANT, GRIZZLY_BEARS, FOREST])
        .counters(P0, &ELSPETH_KNIGHT_ERRANT, CounterKind::Loyalty, 4)
        .build();
    let elspeth = bf(&s, P0, &ELSPETH_KNIGHT_ERRANT);
    let s = settle(&activate(&s, P0, elspeth, 2, vec![], Payment::default()).unwrap());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(s.has_keyword(forest, Keyword::Indestructible));
}

/// Ethersworn Canonist: each player who has cast a nonartifact spell this
/// turn can't cast another; artifact spells are still fine; it counts spells
/// cast before it arrived.
#[test]
fn ethersworn_canonist_limits_nonartifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHERSWORN_CANONIST])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, SOL_RING])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bolts: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .collect();
    let s = cast_from(
        &s,
        P0,
        bolts[0],
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            bolts[1],
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "a second nonartifact spell"
    );
    let s = resolve_top(&s);
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn ethersworn_canonist_counts_earlier_spells() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, ETHERSWORN_CANONIST])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bolts: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .collect();
    let s = cast_from(
        &s,
        P0,
        bolts[0],
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHERSWORN_CANONIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(named(&s, "Ethersworn Canonist").len() == 1);
    assert!(
        cast_from(
            &s,
            P0,
            bolts[1],
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Gustrider Exuberant: sacrificed, creatures with power 5 or greater gain
/// flying (a set fixed as it resolves).
#[test]
fn gustrider_exuberant_gives_big_creatures_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GUSTRIDER_EXUBERANT, YOKED_PLOWBEAST, GRIZZLY_BEARS])
        .build();
    let gust = bf(&s, P0, &GUSTRIDER_EXUBERANT);
    let i = ability_index(&s, gust, "Sacrifice this creature");
    let s = settle(&activate(&s, P0, gust, i, vec![], Payment::default()).unwrap());
    assert!(s.has_keyword(bf(&s, P0, &YOKED_PLOWBEAST), Keyword::Flying));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &GUSTRIDER_EXUBERANT).is_some());
}

/// Invincible Hymn: your life becomes the number of cards in your library
/// (down or up).
#[test]
fn invincible_hymn_sets_life_to_library_size() {
    for (library, life) in [(7usize, 20), (30, 5)] {
        let s = Scenario::new()
            .hand(P0, &[INVINCIBLE_HYMN])
            .library(P0, &vec![FOREST; library])
            .life(P0, life)
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Colorless, 6)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &INVINCIBLE_HYMN,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, library as i32);
    }
}

/// Knight of the Skyward Eye: {3}{G}: +3/+3, once each turn.
#[test]
fn knight_of_the_skyward_eye_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_SKYWARD_EYE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_THE_SKYWARD_EYE);
    let i = ability_index(&s, knight, "+3/+3");
    let s = settle(&activate(&s, P0, knight, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(5), Some(5)));
    assert!(activate(&s, P0, knight, i, vec![], Payment::from_pool()).is_err());
}

/// Knight-Captain of Eos: two Soldier tokens; {W}, sacrifice any Soldier
/// (not only the tokens): prevent all combat damage this turn.
#[test]
fn knight_captain_of_eos_soldiers_and_fog() {
    let s = Scenario::new()
        .hand(P0, &[KNIGHT_CAPTAIN_OF_EOS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &KNIGHT_CAPTAIN_OF_EOS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named(&s, "Soldier Token").len(), 2);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[KNIGHT_CAPTAIN_OF_EOS, AKRASAN_SQUIRE, GRIZZLY_BEARS, PLAINS],
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let captain = bf(&s, P0, &KNIGHT_CAPTAIN_OF_EOS);
    let squire = bf(&s, P0, &AKRASAN_SQUIRE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let plains = bf(&s, P0, &PLAINS);
    let i = ability_index(&s, captain, "Prevent all combat damage");
    let bad = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::tap(&[plains])
    };
    assert!(activate(&s, P0, captain, i, vec![], bad).is_err());
    let s = attack(&s, P0, &[bears], P1);
    let s = settle(&s);
    let good = Payment {
        additional: vec![AdditionalCost::Sacrifice(squire)],
        ..Payment::tap(&[plains])
    };
    let s = settle(&activate(&s, P0, captain, i, vec![], good).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
}

/// Marble Chalice: {T}: gain 1 life.
#[test]
fn marble_chalice_gains_life() {
    let s = Scenario::new().battlefield(P0, &[MARBLE_CHALICE]).build();
    let chalice = bf(&s, P0, &MARBLE_CHALICE);
    let s = settle(&activate(&s, P0, chalice, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Metallurgeon: {W},{T}: regenerate target artifact (only artifacts).
#[test]
fn metallurgeon_regenerates_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[METALLURGEON, MARBLE_CHALICE, GRIZZLY_BEARS])
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let m = bf(&s, P0, &METALLURGEON);
    let chalice = bf(&s, P0, &MARBLE_CHALICE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        activate(
            &s,
            P0,
            m,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            m,
            0,
            vec![Target::Object(chalice)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(chalice)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MARBLE_CHALICE).is_some());
    assert!(s.object(chalice).unwrap().tapped);
}

/// Ranger of Eos: may find up to two creature cards with mana value 1 or
/// less (zero, one or two); a mana value 2 creature can't be chosen.
#[test]
fn ranger_of_eos_fetches_cheap_creatures() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[RANGER_OF_EOS])
            .library(
                P0,
                &[
                    AKRASAN_SQUIRE,
                    LLANOWAR_ELVES,
                    GRIZZLY_BEARS,
                    SAVANNAH_LIONS,
                ],
            )
            .mana(P0, ManaType::White, 4)
            .build()
    };
    let s = setup();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RANGER_OF_EOS,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let squire = find_in_library(&s, P0, &AKRASAN_SQUIRE).unwrap();
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![squire, elves, lions]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![squire, elves]);
    assert!(s.find_in_hand(P0, &AKRASAN_SQUIRE).is_some());
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    // Declined: nothing found.
    let s = setup();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RANGER_OF_EOS,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &AKRASAN_SQUIRE).is_none());
}

/// Resounding Silence: exile target attacking creature; cycling {5}{G}{W}{U}
/// exiles up to two attacking creatures (none is fine) and still draws.
#[test]
fn resounding_silence_exiles_attackers() {
    let attack_setup = || {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .hand(P0, &[RESOUNDING_SILENCE])
            .library(P0, &[FOREST])
            .unknown_library(P1, 10)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
        (attack(&s, P1, &bears, P0), bears)
    };
    let (s, bears) = attack_setup();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        cast(
            &s,
            P0,
            &RESOUNDING_SILENCE,
            vec![Target::Object(bears[0])],
            Payment::from_pool()
        )
        .stack
        .len()
            == 1
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESOUNDING_SILENCE,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).len(), 1);
    // Cycling with both attackers targeted.
    let (s, bears) = attack_setup();
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .add_to(&s);
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_hand(P0, &RESOUNDING_SILENCE).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = run(
        &s,
        vec![Target::Object(bears[0]), Target::Object(bears[1])],
        true,
    );
    assert!(s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).is_empty());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rockcaster Platoon: {4}{G}: 2 damage to each creature with flying and
/// each player (it isn't flying itself).
#[test]
fn rockcaster_platoon_hits_fliers_and_players() {
    let s = Scenario::new()
        .battlefield(P0, &[ROCKCASTER_PLATOON, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let platoon = bf(&s, P0, &ROCKCASTER_PLATOON);
    let s = settle(&activate(&s, P0, platoon, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 2);
    assert_eq!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().damage, 0);
    assert_eq!(s.object(platoon).unwrap().damage, 0);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

/// Sanctum Gargoyle: when it enters you may return target artifact card
/// from your graveyard to your hand (not a nonartifact one).
#[test]
fn sanctum_gargoyle_returns_an_artifact_card() {
    for returns in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[SANCTUM_GARGOYLE])
            .graveyard(P0, &[MARBLE_CHALICE, GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 4)
            .build();
        let chalice = s.find_in_graveyard(P0, &MARBLE_CHALICE).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SANCTUM_GARGOYLE,
            vec![],
            Payment::from_pool(),
        ));
        let s = run(&s, vec![Target::Object(chalice)], returns);
        assert_eq!(s.find_in_hand(P0, &MARBLE_CHALICE).is_some(), returns);
        assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    }
}

/// Scourglass: only during your upkeep; destroys all permanents except
/// artifacts and lands (an artifact creature survives).
#[test]
fn scourglass_destroys_nonartifact_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SCOURGLASS, GRIZZLY_BEARS, SANCTUM_GARGOYLE, CRUSADE, PLAINS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let glass = bf(&s, P0, &SCOURGLASS);
    assert!(activate(&s, P0, glass, 0, vec![], Payment::default()).is_err());
    // The opponent's upkeep: still not allowed.
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(activate(&theirs, P0, glass, 0, vec![], Payment::default()).is_err());
    let turn = s.turn.number;
    let mine = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let t = settle(&activate(&mine, P0, glass, 0, vec![], Payment::default()).unwrap());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P0, &CRUSADE).is_none());
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_on_battlefield(P0, &SANCTUM_GARGOYLE).is_some());
    assert!(t.find_on_battlefield(P0, &PLAINS).is_some());
    assert!(t.find_in_graveyard(P0, &SCOURGLASS).is_some());
}

/// Soul's Grace: life equal to the target creature's power.
#[test]
fn souls_grace_gains_life_equal_to_power() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SOULS_GRACE])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOULS_GRACE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
}

/// Sunseed Nurturer: {T}: {C}; at your end step, with a creature of power 5
/// or greater, you may gain 2 life (and not without one).
#[test]
fn sunseed_nurturer_gains_life_with_a_big_creature() {
    for (big, accept, life) in [(true, true, 22), (true, false, 20), (false, true, 20)] {
        let mut cards = vec![SUNSEED_NURTURER];
        cards.push(if big { YOKED_PLOWBEAST } else { GRIZZLY_BEARS });
        let s = Scenario::new()
            .step(Step::PrecombatMain)
            .battlefield(P0, &cards)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = run(&s, vec![], accept);
        assert_eq!(s.player(P0).life, life, "big: {big}, accept: {accept}");
    }
    let s = Scenario::new().battlefield(P0, &[SUNSEED_NURTURER]).build();
    let n = bf(&s, P0, &SUNSEED_NURTURER);
    let t = activate_for_mana(&s, P0, n, 1, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Welkin Guide: flying; when it enters, target creature gets +2/+2 and
/// flying.
#[test]
fn welkin_guide_boosts_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WELKIN_GUIDE])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &WELKIN_GUIDE, vec![], Payment::from_pool()));
    let s = run(&s, vec![Target::Object(bears)], true);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Yoked Plowbeast: cycling {2}.
#[test]
fn yoked_plowbeast_cycles() {
    let s = Scenario::new()
        .hand(P0, &[YOKED_PLOWBEAST])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &YOKED_PLOWBEAST).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &YOKED_PLOWBEAST).is_some());
}

/// Resounding Silence: it can be cycled with no attacking creature to
/// target, and the cycling still draws a card.
#[test]
fn resounding_silence_cycles_without_targets() {
    let s = Scenario::new()
        .hand(P0, &[RESOUNDING_SILENCE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_hand(P0, &RESOUNDING_SILENCE).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = run(&s, vec![], true);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}
