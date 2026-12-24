//! Behaviour tests for the multicolour Dark Ascension (DKA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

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

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Diregraf Captain: deathtouch; other Zombies get +1/+1; whenever another
/// Zombie you control dies, target opponent loses 1 life.
#[test]
fn diregraf_captain_pumps_zombies_and_drains() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DIREGRAF_CAPTAIN, HIGHBORN_GHOUL, GRIZZLY_BEARS])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .build();
    let c = bf(&s, P0, &DIREGRAF_CAPTAIN);
    let ghoul = bf(&s, P0, &HIGHBORN_GHOUL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(c, Keyword::Deathtouch));
    assert_eq!(stats(&s, c), (Some(2), Some(2)));
    assert_eq!(stats(&s, ghoul), (Some(3), Some(2)));
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
    let s = murder(&s, P1, bears);
    assert_eq!(s.player(P1).life, 20, "not a Zombie");
    let s = murder(&s, P1, ghoul);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Drogskol Captain: flying; other Spirits get +1/+1 and hexproof.
#[test]
fn drogskol_captain_protects_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[DROGSKOL_CAPTAIN, CHAPEL_GEIST, GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let cap = bf(&s, P0, &DROGSKOL_CAPTAIN);
    let geist = bf(&s, P0, &CHAPEL_GEIST);
    assert!(s.has_keyword(cap, Keyword::Flying));
    assert_eq!(stats(&s, geist), (Some(3), Some(4)));
    assert!(s.has_keyword(geist, Keyword::Hexproof));
    assert!(!s.has_keyword(cap, Keyword::Hexproof), "other Spirits only");
    assert!(
        try_cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(geist)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Falkenrath Aristocrat: sacrifice a creature for indestructible; a Human
/// also gives a +1/+1 counter.
#[test]
fn falkenrath_aristocrat_feeds_on_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_ARISTOCRAT, DOOMED_TRAVELER, GRIZZLY_BEARS])
        .build();
    let a = bf(&s, P0, &FALKENRATH_ARISTOCRAT);
    let human = bf(&s, P0, &DOOMED_TRAVELER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(a, Keyword::Flying) && s.has_keyword(a, Keyword::Haste));
    let i = ability_index(&s, a, "Sacrifice a creature");
    let sac = |s: &GameState, v: ObjectId| {
        settle(
            &activate(
                s,
                P0,
                a,
                i,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Sacrifice(v)],
                    ..Payment::from_pool()
                },
            )
            .unwrap(),
        )
    };
    let s = sac(&s, bears);
    assert!(s.has_keyword(a, Keyword::Indestructible));
    assert_eq!(plus(&s, a), 0);
    let s = sac(&s, human);
    assert_eq!(plus(&s, a), 1);
    let s = sac(&s, a);
    assert!(s.find_on_battlefield(P0, &FALKENRATH_ARISTOCRAT).is_none());
}

/// Huntmaster of the Fells: a Wolf and 2 life when it enters.
#[test]
fn huntmaster_of_the_fells_makes_a_wolf_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[HUNTMASTER_OF_THE_FELLS_RAVAGER_OF_THE_FELLS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HUNTMASTER_OF_THE_FELLS_RAVAGER_OF_THE_FELLS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Wolf Token"), 1);
    assert_eq!(s.player(P0).life, 22);
}

/// Huntmaster transforms into Ravager of the Fells (no spells last turn):
/// 2 damage to target opponent and up to one of their creatures.
#[test]
fn ravager_of_the_fells_burns_the_opponent_and_a_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[HUNTMASTER_OF_THE_FELLS_RAVAGER_OF_THE_FELLS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let r = bf(&s, P0, &HUNTMASTER_OF_THE_FELLS_RAVAGER_OF_THE_FELLS);
    assert_eq!(stats(&s, r), (Some(4), Some(4)));
    assert!(s.has_keyword(r, Keyword::Trample));
    // The second target is optional.
    let s = build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Unchosen]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Immerwolf: intimidate; other Wolves and Werewolves get +1/+1; non-Human
/// Werewolves you control can't transform.
#[test]
fn immerwolf_buffs_wolves_and_werewolves() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                IMMERWOLF,
                PYREHEART_WOLF,
                HINTERLAND_HERMIT_HINTERLAND_SCOURGE,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let im = bf(&s, P0, &IMMERWOLF);
    assert!(s.has_keyword(im, Keyword::Intimidate));
    assert_eq!(stats(&s, im), (Some(2), Some(2)));
    let wolf = bf(&s, P0, &PYREHEART_WOLF);
    assert_eq!(stats(&s, wolf), (Some(2), Some(2)));
    let hermit = bf(&s, P0, &HINTERLAND_HERMIT_HINTERLAND_SCOURGE);
    assert_eq!(stats(&s, hermit), (Some(3), Some(2)));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
}

/// Immerwolf: a non-Human Werewolf can't transform back; a Human one can.
#[test]
fn immerwolf_stops_non_human_werewolves_from_transforming() {
    let build = |back: bool| {
        let sc = Scenario::new()
            .battlefield(P0, &[IMMERWOLF])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if back {
            sc.battlefield_transformed(P0, &[HINTERLAND_HERMIT_HINTERLAND_SCOURGE])
        } else {
            sc.battlefield(P0, &[HINTERLAND_HERMIT_HINTERLAND_SCOURGE])
        }
        .build()
    };
    let to_upkeep = |s: &GameState| {
        let s = advance_until(s, |s| {
            s.turn.number == 2 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
        });
        settle(&s)
    };
    let s = build(true);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = to_upkeep(&s);
    let h = bf(&s, P0, &HINTERLAND_HERMIT_HINTERLAND_SCOURGE);
    assert_eq!(
        face_name(&s, h),
        "Hinterland Scourge",
        "can't transform back"
    );
    let s = to_upkeep(&build(false));
    let h = bf(&s, P0, &HINTERLAND_HERMIT_HINTERLAND_SCOURGE);
    assert_eq!(
        face_name(&s, h),
        "Hinterland Scourge",
        "a Human can transform"
    );
}

/// Sorin, Lord of Innistrad: +1 Vampire token with lifelink.
#[test]
fn sorin_makes_a_lifelink_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_LORD_OF_INNISTRAD])
        .build();
    let sorin = bf(&s, P0, &SORIN_LORD_OF_INNISTRAD);
    let i = ability_index(&s, sorin, "Create a 1/1 black Vampire");
    let s = settle(&activate(&s, P0, sorin, i, vec![], Payment::default()).unwrap());
    let t = s
        .permanents()
        .find(|o| o.card.name == "Vampire Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(stats(&s, t), (Some(1), Some(1)));
    assert!(s.has_keyword(t, Keyword::Lifelink));
    assert_eq!(s.object(sorin).unwrap().counter(&CounterKind::Loyalty), 4);
}

/// Sorin −2: an emblem; emblems are cumulative.
#[test]
fn sorin_emblems_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_LORD_OF_INNISTRAD, GRIZZLY_BEARS])
        .counters(P0, &SORIN_LORD_OF_INNISTRAD, CounterKind::Loyalty, 3)
        .build();
    let sorin = bf(&s, P0, &SORIN_LORD_OF_INNISTRAD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, sorin, "emblem");
    let s = settle(&activate(&s, P0, sorin, i, vec![], Payment::default()).unwrap());
    assert_eq!(stats(&s, bears), (Some(3), Some(2)));
}

/// Sorin −6: destroy up to three creatures and/or other planeswalkers and
/// return each card put into a graveyard this way under your control
/// (tokens don't come back).
#[test]
fn sorin_steals_what_he_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_LORD_OF_INNISTRAD])
        .counters(P0, &SORIN_LORD_OF_INNISTRAD, CounterKind::Loyalty, 3)
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, THRABEN_PUREBLOODS, SORIN_LORD_OF_INNISTRAD],
        )
        .build();
    let sorin = bf(&s, P0, &SORIN_LORD_OF_INNISTRAD);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let pure = bf(&s, P1, &THRABEN_PUREBLOODS);
    let other = bf(&s, P1, &SORIN_LORD_OF_INNISTRAD);
    let i = ability_index(&s, sorin, "Destroy up to three");
    // Sorin himself isn't a legal target ("other planeswalkers").
    assert!(
        activate(
            &s,
            P0,
            sorin,
            i,
            vec![Target::Object(sorin)],
            Payment::default()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            sorin,
            i,
            vec![
                Target::Object(bears),
                Target::Object(pure),
                Target::Object(other),
            ],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &THRABEN_PUREBLOODS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Stromkirk Captain: first strike; other Vampires get +1/+1 and first strike.
#[test]
fn stromkirk_captain_buffs_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[STROMKIRK_CAPTAIN, FALKENRATH_TORTURER, GRIZZLY_BEARS])
        .build();
    let c = bf(&s, P0, &STROMKIRK_CAPTAIN);
    let v = bf(&s, P0, &FALKENRATH_TORTURER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(c, Keyword::FirstStrike));
    assert_eq!(stats(&s, c), (Some(2), Some(2)));
    assert_eq!(stats(&s, v), (Some(3), Some(2)));
    assert!(s.has_keyword(v, Keyword::FirstStrike));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
}

/// Havengul Lich and an opponent's Shivan Dragon in their graveyard, with
/// plenty of red mana: the Lich's ability has resolved on the Dragon.
fn lich_on_shivan() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[HAVENGUL_LICH])
        .graveyard(P1, &[SHIVAN_DRAGON])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 12)
        .build();
    let lich = bf(&s, P0, &HAVENGUL_LICH);
    let dragon = s.find_in_graveyard(P1, &SHIVAN_DRAGON).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            lich,
            0,
            vec![Target::Object(dragon)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    (s, lich, dragon)
}

/// Havengul Lich: the creature card may be cast from the opponent's
/// graveyard this turn; when it's cast, the Lich gains its activated
/// abilities until end of turn (Shivan Dragon's firebreathing), found on
/// the spell the card became (rule 400.7h).
#[test]
fn havengul_lich_casts_from_a_graveyard_and_gains_its_abilities() {
    let (s, lich, dragon) = lich_on_shivan();
    let s = settle(&cast_from(&s, P0, dragon, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    let pump = ability_index(&s, lich, "+1/+0");
    let s = settle(&activate(&s, P0, lich, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, lich), (Some(5), Some(4)));
}

/// Havengul Lich: casting another creature spell doesn't trigger "when you
/// cast it"; the Lich gains nothing.
#[test]
fn havengul_lich_gains_nothing_from_another_spell() {
    let (s, lich, _) = lich_on_shivan();
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.abilities_of(lich).len(), 1, "only its own ability");
}

/// Havengul Lich ruling: the abilities last until end of turn.
#[test]
fn havengul_lich_loses_the_abilities_at_end_of_turn() {
    let (s, lich, dragon) = lich_on_shivan();
    let s = settle(&cast_from(&s, P0, dragon, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.abilities_of(lich).len(), 2);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.abilities_of(lich).len(), 1);
}
