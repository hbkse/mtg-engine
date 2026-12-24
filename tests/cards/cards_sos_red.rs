//! Behaviour tests for the red Secrets of Strixhaven (SOS) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Resolves everything on the stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

#[test]
fn living_history() {
    let s = Scenario::new()
        .hand(P0, &[LIVING_HISTORY, PULL_FROM_THE_GRAVE])
        .graveyard(P0, &[BEAR_CUB])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_all(&cast(&s, P0, &LIVING_HISTORY, vec![], Payment::from_pool()));
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 1);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);

    // No card left the graveyard yet: attacking doesn't trigger.
    let quiet = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let quiet = attack(&quiet, P0, &[lions], P1);
    assert!(quiet.stack.is_empty() && quiet.pending.is_none());

    // After a card left it: +2/+0 to a target attacking creature.
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(lions), Some(4), "2/1 +2/+0");
}

#[test]
fn tackle_artist() {
    // Opus: one counter for a three-mana spell, two for a five-mana one.
    let s = Scenario::new()
        .battlefield(P0, &[TACKLE_ARTIST])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let artist = bf(&s, P0, &TACKLE_ARTIST);
    let counters = |s: &GameState| {
        s.object(artist)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(counters(&s), 1);
    let s = cast(&s, P0, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(counters(&s), 3);
}

#[test]
fn thunderdrum_soloist() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERDRUM_SOLOIST])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);
    let s = cast(&s, P0, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "five mana: 3 damage instead");
}

#[test]
fn improvisation_capstone() {
    // Exile until total mana value 4 or more; cast any of them for free.
    let s = Scenario::new()
        .hand(P0, &[IMPROVISATION_CAPSTONE])
        .library(P0, &[MUSES_ENCOURAGEMENT, FOREST])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPROVISATION_CAPSTONE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 1, "Muse's Encouragement alone is 5");
    let card = s.exile[0];
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
    exiled(&s, &IMPROVISATION_CAPSTONE);
}

#[test]
fn steal_the_show() {
    // One or both: here both. P1 discards two and draws two; 2 damage for
    // the two instants and sorceries in P0's graveyard.
    let s = Scenario::new()
        .hand(P0, &[STEAL_THE_SHOW])
        .hand(P1, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .graveyard(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let card = s.find_in_hand(P0, &STEAL_THE_SHOW).unwrap();
    let both = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1), Target::Object(lions)])
            .modes(vec![0, 1])
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let both = resolve_top(&both);
    let hand = both.player(P1).hand.clone();
    let both = choose(&both, P1, hand);
    assert_eq!(both.player(P1).hand.len(), 2, "discarded two, drew two");
    assert!(both.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());

    // Just one mode: the damage.
    let one = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(lions)])
            .modes(vec![1])
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let one = resolve_top(&one);
    assert!(one.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(one.player(P1).hand.len(), 2);
}

#[test]
fn choreographed_sparks() {
    // Copy a creature spell: a token with haste, sacrificed at the next end
    // step.
    let s = Scenario::new()
        .hand(P0, &[SAVANNAH_LIONS, CHOREOGRAPHED_SPARKS])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let lions_spell = s.stack.last().unwrap().source_object();
    let card = s.find_in_hand(P0, &CHOREOGRAPHED_SPARKS).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(lions_spell)])
            .modes(vec![1])
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_all(&s);
    let lions: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Savannah Lions")
        .map(|o| o.id)
        .collect();
    assert_eq!(lions.len(), 2);
    let token = *lions
        .iter()
        .find(|id| s.object(**id).unwrap().card.is_token)
        .unwrap();
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.object(token).is_none(), "sacrificed");
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// P0 casts and resolves an ad hoc {0} sorcery with no effect.
fn free_spell(s: &GameState) -> GameState {
    let spell = CardDefinition::sorcery(OracleId::new("nothing"), "Nothing Much", "{0}")
        .spell(vec![], Effect::Sequence(vec![]));
    let s = Scenario::new().card_in_hand(P0, spell).add_to(s);
    let card = s.find_in_hand_named(P0, "Nothing Much").unwrap();
    cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap()
}

/// Casts `card` from P0's graveyard with flashback.
fn flashback(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let card = s.find_in_graveyard(P0, card).unwrap();
    cast_from(
        s,
        P0,
        card,
        targets,
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .unwrap()
}

#[test]
fn ancestral_anger() {
    // One Ancestral Anger in the graveyard: trample and +2/+0; draw.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[ANCESTRAL_ANGER])
        .graveyard(P0, &[ANCESTRAL_ANGER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_ANGER,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(lions), Some(4));
    assert!(s.has_keyword(lions, Keyword::Trample));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn archaics_agony() {
    // Three colors: 3 damage to a 2/1, 2 excess: exile two, playable.
    let s = Scenario::new()
        .hand(P0, &[ARCHAICS_AGONY])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCHAICS_AGONY,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    let forest = exiled(&s, &FOREST);
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    exiled(&s, &BEAR_CUB);
}

#[test]
fn artistic_process() {
    let s = Scenario::new()
        .hand(P0, &[ARTISTIC_PROCESS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    // 6 damage to target creature.
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &ARTISTIC_PROCESS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(one.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    // 2 damage to each creature P0 doesn't control.
    let two = resolve_top(&cast_mode(
        &s,
        P0,
        &ARTISTIC_PROCESS,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(two.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(two.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(two.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // A 3/3 flying Elemental with haste.
    let three = resolve_top(&cast_mode(
        &s,
        P0,
        &ARTISTIC_PROCESS,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    let elementals = tokens_named(&three, P0, "Elemental Token");
    assert_eq!(elementals.len(), 1);
    assert!(three.has_keyword(elementals[0], Keyword::Haste));
    assert!(three.has_keyword(elementals[0], Keyword::Flying));
}

#[test]
fn blazing_firesinger() {
    // Enters prepared; Seething Song adds {R}{R}{R}{R}{R}.
    let s = Scenario::new()
        .hand(P0, &[BLAZING_FIRESINGER_SEETHING_SONG])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLAZING_FIRESINGER_SEETHING_SONG,
        vec![],
        Payment::from_pool(),
    ));
    let dwarf = bf(&s, P0, &BLAZING_FIRESINGER_SEETHING_SONG);
    assert!(is_prepared(&s, dwarf));
    let s = resolve_top(&cast_prepared(&s, P0, dwarf, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 5);
}

#[test]
fn charging_strifeknight() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARGING_STRIFEKNIGHT])
        .hand(P0, &[FOREST])
        .library(P0, &[BEAR_CUB])
        .build();
    let knight = bf(&s, P0, &CHARGING_STRIFEKNIGHT);
    assert!(s.has_keyword(knight, Keyword::Haste));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = activate(
        &s,
        P0,
        knight,
        1,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn duel_tactics() {
    // 1 damage; the creature can't block this turn.
    let s = Scenario::new()
        .hand(P0, &[DUEL_TACTICS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUEL_TACTICS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 1);
    // Flashback {1}{R}: cast again from the graveyard, then exiled.
    let again = resolve_top(&flashback(&s, &DUEL_TACTICS, vec![Target::Object(bear)]));
    assert!(again.find_in_graveyard(P1, &BEAR_CUB).is_some());
    exiled(&again, &DUEL_TACTICS);

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: lions,
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn emeritus_of_conflict() {
    // The third spell each turn prepares it; Lightning Bolt deals 3.
    let s = Scenario::new()
        .battlefield(P0, &[EMERITUS_OF_CONFLICT_LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let emeritus = bf(&s, P0, &EMERITUS_OF_CONFLICT_LIGHTNING_BOLT);
    assert!(s.has_keyword(emeritus, Keyword::FirstStrike));
    let s = resolve_top(&free_spell(&s));
    let s = resolve_top(&free_spell(&s));
    assert!(s.stack.is_empty());
    assert!(!is_prepared(&s, emeritus));
    let s = free_spell(&s);
    assert_eq!(s.stack.len(), 2, "the third spell triggers");
    let s = resolve_top(&resolve_top(&s));
    assert!(is_prepared(&s, emeritus));
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            emeritus,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn expressive_firedancer() {
    // +1/+1; double strike too with five mana spent.
    let s = Scenario::new()
        .battlefield(P0, &[EXPRESSIVE_FIREDANCER])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let dancer = bf(&s, P0, &EXPRESSIVE_FIREDANCER);
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.power(dancer), Some(3));
    assert!(!s.has_keyword(dancer, Keyword::DoubleStrike));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUSES_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(dancer), Some(4));
    assert!(s.has_keyword(dancer, Keyword::DoubleStrike));
}

#[test]
fn flashback_card() {
    // The instant gains flashback for its mana cost.
    let s = Scenario::new()
        .hand(P0, &[FLASHBACK])
        .graveyard(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let study = s.find_in_graveyard(P0, &QUICK_STUDY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLASHBACK,
        vec![Target::Object(study)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&flashback(&s, &QUICK_STUDY, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2);
    exiled(&s, &QUICK_STUDY);
}

#[test]
fn garrison_excavator() {
    // Two cards leaving the graveyard at once: one Spirit.
    let s = Scenario::new()
        .battlefield(P0, &[GARRISON_EXCAVATOR])
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[PULL_FROM_THE_GRAVE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let excavator = bf(&s, P0, &GARRISON_EXCAVATOR);
    assert!(s.has_keyword(excavator, Keyword::Menace));
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        vec![Target::Object(lions), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 1);
}

#[test]
fn goblin_glasswright() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_GLASSWRIGHT_CRAFT_WITH_PRIDE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_GLASSWRIGHT_CRAFT_WITH_PRIDE,
        vec![],
        Payment::from_pool(),
    ));
    let goblin = bf(&s, P0, &GOBLIN_GLASSWRIGHT_CRAFT_WITH_PRIDE);
    assert!(is_prepared(&s, goblin));
    let s = resolve_top(&cast_prepared(&s, P0, goblin, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 1);
}

#[test]
fn heated_argument() {
    let run = |graveyard: &[OracleId], exile: bool| {
        let s = Scenario::new()
            .hand(P0, &[HEATED_ARGUMENT])
            .graveyard(P0, graveyard)
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 5)
            .build();
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let s = resolve_top(&cast(
            &s,
            P0,
            &HEATED_ARGUMENT,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        option(&s, P0, usize::from(exile))
    };
    // Exiling a card: 2 damage to the creature's controller too.
    let s = run(&[FOREST], true);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    exiled(&s, &FOREST);
    assert_eq!(s.player(P1).life, 18);
    // Declining: no damage.
    let s = run(&[FOREST], false);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 20);
    // Nothing to exile: no damage.
    let s = run(&[], true);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn impractical_joke() {
    let s = Scenario::new()
        .hand(P0, &[IMPRACTICAL_JOKE, IMPRACTICAL_JOKE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPRACTICAL_JOKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert!(s.command.iter().any(|&id| {
        s.object(id).unwrap().card.abilities.iter().any(|a| {
            matches!(
                a,
                Ability::Static(StaticAbility::DamageCantBePrevented { .. })
            )
        })
    }));
    // Up to one: no target.
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPRACTICAL_JOKE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

#[test]
fn maelstrom_artisan() {
    // Haste, enters prepared; Rocket Volley destroys a nonbasic land.
    let s = Scenario::new()
        .hand(P0, &[MAELSTROM_ARTISAN_ROCKET_VOLLEY])
        .battlefield(P1, &[EVOLVING_WILDS, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAELSTROM_ARTISAN_ROCKET_VOLLEY,
        vec![],
        Payment::from_pool(),
    ));
    let artisan = bf(&s, P0, &MAELSTROM_ARTISAN_ROCKET_VOLLEY);
    assert!(s.has_keyword(artisan, Keyword::Haste));
    assert!(is_prepared(&s, artisan));
    let forest = bf(&s, P1, &FOREST);
    assert!(
        cast_prepared(
            &s,
            P0,
            artisan,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a basic land"
    );
    let wilds = bf(&s, P1, &EVOLVING_WILDS);
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            artisan,
            vec![Target::Object(wilds)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &EVOLVING_WILDS).is_some());
}

#[test]
fn magmablood_archaic() {
    // Converge: red and black, two counters. An instant cast with blue:
    // creatures get +1/+0.
    let s = Scenario::new()
        .hand(P0, &[MAGMABLOOD_ARCHAIC, QUICK_STUDY])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGMABLOOD_ARCHAIC,
        vec![],
        Payment::from_pool(),
    ));
    let archaic = bf(&s, P0, &MAGMABLOOD_ARCHAIC);
    assert_eq!(s.power(archaic), Some(4));
    assert!(s.has_keyword(archaic, Keyword::Reach));
    assert!(s.has_keyword(archaic, Keyword::Trample));
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .add_to(&s);
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(s.power(lions), Some(4), "blue and red: +2/+0");
    assert_eq!(s.power(archaic), Some(6));
}

#[test]
fn mica_reader_of_ruins() {
    // Sacrificing an artifact copies the spell; declining doesn't.
    let base = Scenario::new()
        .battlefield(P0, &[MICA_READER_OF_RUINS, TABLET_OF_DISCOVERY])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let tablet = bf(&base, P0, &TABLET_OF_DISCOVERY);
    let s = cast(&base, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![tablet]);
    assert!(s.find_in_graveyard(P0, &TABLET_OF_DISCOVERY).is_some());
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 4);

    let s = cast(&base, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_on_battlefield(P0, &TABLET_OF_DISCOVERY).is_some());
}

#[test]
fn molten_core_maestro() {
    // A counter; with five mana spent, {R} equal to its power too.
    let s = Scenario::new()
        .battlefield(P0, &[MOLTEN_CORE_MAESTRO])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let maestro = bf(&s, P0, &MOLTEN_CORE_MAESTRO);
    assert!(s.has_keyword(maestro, Keyword::Menace));
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.power(maestro), Some(3));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUSES_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(maestro), Some(4));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
}

#[test]
fn pigment_wrangler() {
    // Striking Palette: the next instant or sorcery this turn is copied.
    let s = Scenario::new()
        .hand(P0, &[PIGMENT_WRANGLER_STRIKING_PALETTE, QUICK_STUDY])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIGMENT_WRANGLER_STRIKING_PALETTE,
        vec![],
        Payment::from_pool(),
    ));
    let wrangler = bf(&s, P0, &PIGMENT_WRANGLER_STRIKING_PALETTE);
    assert!(s.has_keyword(wrangler, Keyword::Flying));
    assert!(is_prepared(&s, wrangler));
    let s = resolve_top(&cast_prepared(&s, P0, wrangler, vec![], Payment::from_pool()).unwrap());
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 4);
}

#[test]
fn rearing_embermare() {
    let s = Scenario::new()
        .battlefield(P0, &[REARING_EMBERMARE])
        .build();
    let mare = bf(&s, P0, &REARING_EMBERMARE);
    assert!(s.has_keyword(mare, Keyword::Reach));
    assert!(s.has_keyword(mare, Keyword::Haste));
}

#[test]
fn rubble_rouser() {
    // Enters: may discard a card to draw one.
    let base = Scenario::new()
        .hand(P0, &[RUBBLE_ROUSER, FOREST])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &base,
        P0,
        &RUBBLE_ROUSER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&s, P0, vec![forest]);
    assert!(looted.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    assert!(kept.find_in_hand(P0, &BEAR_CUB).is_none());

    // {T}, exile a card from the graveyard: {R}, and 1 damage to each
    // opponent from the reflexive trigger.
    let s = Scenario::new()
        .battlefield(P0, &[RUBBLE_ROUSER])
        .graveyard(P0, &[FOREST])
        .build();
    let rouser = bf(&s, P0, &RUBBLE_ROUSER);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = activate(
        &s,
        P0,
        rouser,
        1,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Exile(forest)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    exiled(&s, &FOREST);
    assert_eq!(s.stack.len(), 1, "the reflexive trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn strife_scholar() {
    // Ward—Pay 2 life; enters prepared; Awaken the Ages: two Spirits.
    let s = Scenario::new()
        .hand(P0, &[STRIFE_SCHOLAR_AWAKEN_THE_AGES])
        .mana(P0, ManaType::Red, 9)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRIFE_SCHOLAR_AWAKEN_THE_AGES,
        vec![],
        Payment::from_pool(),
    ));
    let scholar = bf(&s, P0, &STRIFE_SCHOLAR_AWAKEN_THE_AGES);
    assert!(is_prepared(&s, scholar));
    let s = resolve_top(&cast_prepared(&s, P0, scholar, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 2);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STRIFE_SCHOLAR_AWAKEN_THE_AGES])
        .hand(P1, &[LAST_GASP])
        .mana(P1, ManaType::Black, 2)
        .build();
    let scholar = bf(&s, P0, &STRIFE_SCHOLAR_AWAKEN_THE_AGES);
    let s = cast(
        &s,
        P1,
        &LAST_GASP,
        vec![Target::Object(scholar)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    let s = resolve_top(&s);
    let s = pay(&s, P1, Some(Payment::default()));
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P0, &STRIFE_SCHOLAR_AWAKEN_THE_AGES)
            .is_some()
    );
}

#[test]
fn tablet_of_discovery() {
    // Enters: mill a card, which may be played this turn.
    let s = Scenario::new()
        .hand(
            P0,
            &[TABLET_OF_DISCOVERY, EXPRESSIVE_FIREDANCER, TOME_BLAST],
        )
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &TABLET_OF_DISCOVERY,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());

    // {T}: Add {R}.
    let tablet = bf(&s, P0, &TABLET_OF_DISCOVERY);
    let red = activate(&s, P0, tablet, 1, vec![], Payment::default()).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    // {T}: Add {R}{R}, only for instant and sorcery spells.
    let s = activate(&s, P0, tablet, 2, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(
        try_cast(&s, P0, &EXPRESSIVE_FIREDANCER, vec![], Payment::from_pool()).is_err(),
        "a creature spell"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOME_BLAST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn tome_blast() {
    let s = Scenario::new()
        .hand(P0, &[TOME_BLAST])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOME_BLAST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    // Flashback {4}{R}.
    let s = resolve_top(&flashback(&s, &TOME_BLAST, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    exiled(&s, &TOME_BLAST);
}

#[test]
fn unsubtle_mockery() {
    let s = Scenario::new()
        .hand(P0, &[UNSUBTLE_MOCKERY])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUBTLE_MOCKERY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "surveiled away");
}

#[test]
fn zealous_lorecaster() {
    let s = Scenario::new()
        .hand(P0, &[ZEALOUS_LORECASTER])
        .graveyard(P0, &[QUICK_STUDY])
        .mana(P0, ManaType::Red, 6)
        .build();
    let study = s.find_in_graveyard(P0, &QUICK_STUDY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZEALOUS_LORECASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(study)]));
    assert!(s.find_in_hand(P0, &QUICK_STUDY).is_some());
}

/// Thunderdrum Soloist: a prepared copy cast for five mana and countered
/// before the opus resolves ceased to exist, but the opus reads the mana
/// spent on it as it last existed (rules 608.2h / 113.7a).
#[test]
fn thunderdrum_soloist_remembers_a_countered_prepared_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERDRUM_SOLOIST, INFIRMARY_HEALER_STREAM_OF_LIFE])
        .prepared(P0, &INFIRMARY_HEALER_STREAM_OF_LIFE)
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 5)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let healer = s
        .find_on_battlefield(P0, &INFIRMARY_HEALER_STREAM_OF_LIFE)
        .unwrap();
    let copy = prepared_copy(&s, healer);
    let s = apply(
        &s,
        GameAction::cast(P0, copy)
            .targets(vec![Target::Player(P0)])
            .x(4)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the copy and the opus");
    let spell = s
        .stack
        .iter()
        .find_map(|e| match e.source {
            mtg_engine::stack::StackSource::Spell(id) => Some(id),
            _ => None,
        })
        .unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the copy was countered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "five mana was spent: 3 damage");
}
