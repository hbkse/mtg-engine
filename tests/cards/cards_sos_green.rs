//! Behaviour tests for the green Secrets of Strixhaven (SOS) cards: each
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

#[test]
fn aberrant_manawurm() {
    let s = Scenario::new()
        .battlefield(P0, &[ABERRANT_MANAWURM])
        .hand(P0, &[MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let wurm = bf(&s, P0, &ABERRANT_MANAWURM);
    let s = cast(&s, P0, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.power(wurm), Some(7), "+5/+0");
    assert_eq!(s.toughness(wurm), Some(5));
}

#[test]
fn germination_practicum() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GERMINATION_PRACTICUM])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GERMINATION_PRACTICUM,
        vec![],
        Payment::from_pool(),
    ));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let bear = bf(&s, P1, &BEAR_CUB);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    exiled(&s, &GERMINATION_PRACTICUM);
    assert_eq!(s.delayed_triggers.len(), 1, "paradigm's delayed ability");
}

#[test]
fn hungry_graffalon() {
    // Increment: five mana is more than its power 3.
    let s = Scenario::new()
        .battlefield(P0, &[HUNGRY_GRAFFALON])
        .hand(P0, &[MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let giraffe = bf(&s, P0, &HUNGRY_GRAFFALON);
    assert!(s.has_keyword(giraffe, Keyword::Reach));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUSES_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(giraffe)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn wild_hypothesis() {
    let s = Scenario::new()
        .hand(P0, &[WILD_HYPOTHESIS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WILD_HYPOTHESIS,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let fractals = tokens_named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 1);
    assert_eq!(s.power(fractals[0]), Some(3));
    let c = s.characteristics(fractals[0]).unwrap();
    assert_eq!(c.colors, vec![Color::Green, Color::Blue]);
}

#[test]
fn zimones_experiment() {
    // Reveal a land and a creature: the land onto the battlefield tapped,
    // the creature into your hand, the rest on the bottom.
    let s = Scenario::new()
        .hand(P0, &[ZIMONES_EXPERIMENT])
        .library(
            P0,
            &[
                QUICK_STUDY,
                FOREST,
                SAVANNAH_LIONS,
                BEAR_CUB,
                MOUNTAIN,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZIMONES_EXPERIMENT,
        vec![],
        Payment::from_pool(),
    ));
    let lib = s.player(P0).library.clone();
    let s = choose(&s, P0, vec![lib[1], lib[2]]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Forest",
        "the sixth card stays on top"
    );
}

#[test]
fn slumbering_trudge() {
    // X = 1: two stun counters, tapped; X = 3: none, untapped.
    let one = Scenario::new()
        .hand(P0, &[SLUMBERING_TRUDGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let one = resolve_top(&cast_x(
        &one,
        P0,
        &SLUMBERING_TRUDGE,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let trudge = bf(&one, P0, &SLUMBERING_TRUDGE);
    let stun = CounterKind::Named("stun".to_string());
    assert_eq!(one.object(trudge).unwrap().counter(&stun), 2);
    assert!(one.object(trudge).unwrap().tapped);
    let three = Scenario::new()
        .hand(P0, &[SLUMBERING_TRUDGE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let three = resolve_top(&cast_x(
        &three,
        P0,
        &SLUMBERING_TRUDGE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let trudge = bf(&three, P0, &SLUMBERING_TRUDGE);
    assert_eq!(three.object(trudge).unwrap().counter(&stun), 0);
    assert!(!three.object(trudge).unwrap().tapped);
}

#[test]
fn wildgrowth_archaic() {
    // Cast with green and two colorless: one color, one counter. A creature
    // spell cast with white and green: two more counters on it.
    let s = Scenario::new()
        .hand(P0, &[WILDGROWTH_ARCHAIC, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILDGROWTH_ARCHAIC,
        vec![],
        Payment::from_pool(),
    ));
    let archaic = bf(&s, P0, &WILDGROWTH_ARCHAIC);
    assert_eq!(s.power(archaic), Some(1));
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1,
        "one color: white"
    );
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

/// P0 gains 1 life this turn (an ad hoc {0} sorcery).
fn gain_life_first(s: &GameState) -> GameState {
    let gain = CardDefinition::sorcery(OracleId::new("gain"), "Gain One", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new().card_in_hand(P0, gain).add_to(s);
    let card = s.find_in_hand_named(P0, "Gain One").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// A 0/3 creature with no abilities.
fn test_wall() -> CardDefinition {
    CardDefinition::creature(OracleId::new("wall"), "Test Wall", "{0}", &["Wall"], 0, 3)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Passes until the declare attackers decision.
fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// The first card named `name` in `p`'s library.
fn in_library(s: &GameState, p: PlayerId, name: &str) -> ObjectId {
    s.player(p)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == name)
        .unwrap_or_else(|| panic!("no {name} in {p}'s library"))
}

#[test]
fn additive_evolution() {
    // Enters: a Fractal with three +1/+1 counters.
    let s = Scenario::new()
        .hand(P0, &[ADDITIVE_EVOLUTION])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &ADDITIVE_EVOLUTION,
        vec![],
        Payment::from_pool(),
    ));
    let fractals = tokens_named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 1);
    assert_eq!(s.power(fractals[0]), Some(3));

    // Beginning of combat on your turn: a counter and vigilance.
    let s = Scenario::new()
        .battlefield(P0, &[ADDITIVE_EVOLUTION, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn ambitious_augmenter() {
    // Increment: five mana spent on a spell puts a counter on it; when it
    // dies with counters, a Fractal gets them.
    let s = Scenario::new()
        .battlefield(P0, &[AMBITIOUS_AUGMENTER])
        .hand(P0, &[MUSES_ENCOURAGEMENT, LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let turtle = bf(&s, P0, &AMBITIOUS_AUGMENTER);
    let s = keep_all(&resolve_all(&cast(
        &s,
        P0,
        &MUSES_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(plus_ones(&s, turtle), 1);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(turtle)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    let fractals = tokens_named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 1);
    assert_eq!(plus_ones(&s, fractals[0]), 1);
    assert_eq!(s.power(fractals[0]), Some(1));

    // Without counters: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[AMBITIOUS_AUGMENTER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let turtle = bf(&s, P0, &AMBITIOUS_AUGMENTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(turtle)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &AMBITIOUS_AUGMENTER).is_some());
    assert!(s.stack.is_empty());
    assert!(tokens_named(&s, P0, "Fractal Token").is_empty());
}

#[test]
fn burrog_barrage() {
    // No other instant or sorcery this turn: 2 damage, the 0/3 survives.
    let base = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, test_wall())
        .hand(P0, &[BURROG_BARRAGE])
        .mana(P0, ManaType::Green, 2);
    let s = base.clone().build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURROG_BARRAGE,
        vec![Target::Object(bear), Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.object(wall).unwrap().damage, 2);

    // After another instant (Opt): +1/+0, 3 damage kills it.
    let s = base
        .clone()
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURROG_BARRAGE,
        vec![Target::Object(bear), Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.find_in_graveyard_named(P1, "Test Wall").is_some());

    // Up to one: with no second target, no damage.
    let s = base.build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURROG_BARRAGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BURROG_BARRAGE).is_some());
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn chelonian_tackle() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CHELONIAN_TACKLE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHELONIAN_TACKLE,
        vec![Target::Object(bear), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.toughness(bear), Some(12));
    assert_eq!(s.object(bear).unwrap().damage, 4);
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

#[test]
fn comforting_counsel() {
    // The fifth growth counter: creatures you control get +3/+3.
    let s = Scenario::new()
        .battlefield(P0, &[COMFORTING_COUNSEL, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(
            P0,
            &COMFORTING_COUNSEL,
            CounterKind::Named("growth".into()),
            4,
        )
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert_eq!(s.power(bear), Some(2));
    let s = resolve_all(&gain_life_first(&s));
    let counsel = bf(&s, P0, &COMFORTING_COUNSEL);
    assert_eq!(
        s.object(counsel)
            .unwrap()
            .counter(&CounterKind::Named("growth".into())),
        5
    );
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(5));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn efflorescence() {
    let base = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[EFFLORESCENCE])
        .mana(P0, ManaType::Green, 3);
    let s = base.clone().build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EFFLORESCENCE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_ones(&s, bear), 2);
    assert!(!s.has_keyword(bear, Keyword::Trample));
    assert!(!s.has_keyword(bear, Keyword::Indestructible));

    // Infusion: trample and indestructible too.
    let s = gain_life_first(&base.build());
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EFFLORESCENCE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_ones(&s, bear), 2);
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn emeritus_of_abundance() {
    // Enters prepared; Regrowth returns a card from your graveyard.
    let s = Scenario::new()
        .hand(P0, &[EMERITUS_OF_ABUNDANCE_REGROWTH])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERITUS_OF_ABUNDANCE_REGROWTH,
        vec![],
        Payment::from_pool(),
    ));
    let elf = bf(&s, P0, &EMERITUS_OF_ABUNDANCE_REGROWTH);
    assert!(s.has_keyword(elf, Keyword::Vigilance));
    assert!(is_prepared(&s, elf));
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast_prepared(
        &s,
        P0,
        elf,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(!is_prepared(&s, elf));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());

    // Attacking with eight lands: prepared again; with seven: no trigger.
    let with_lands = |n: usize| {
        Scenario::new()
            .battlefield(P0, &[EMERITUS_OF_ABUNDANCE_REGROWTH])
            .battlefield(P0, &vec![FOREST; n])
            .build()
    };
    let s = to_attackers(&with_lands(8));
    let elf = bf(&s, P0, &EMERITUS_OF_ABUNDANCE_REGROWTH);
    let s = attack(&s, P0, &[elf], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(is_prepared(&s, elf));
    let s = to_attackers(&with_lands(7));
    let elf = bf(&s, P0, &EMERITUS_OF_ABUNDANCE_REGROWTH);
    let s = attack(&s, P0, &[elf], P1);
    assert!(s.stack.is_empty());
    assert!(!is_prepared(&s, elf));
}

#[test]
fn emil_vastlands_roamer() {
    // Creatures you control with +1/+1 counters have trample; a Fractal
    // with a counter per differently named land (Forest, Forest, Mountain,
    // Plains: three).
    let s = Scenario::new()
        .battlefield(P0, &[EMIL_VASTLANDS_ROAMER, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, PLAINS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let emil = bf(&s, P0, &EMIL_VASTLANDS_ROAMER);
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P0, &SAVANNAH_LIONS), Keyword::Trample));
    assert!(!s.has_keyword(emil, Keyword::Trample));
    let s = activate(&s, P0, emil, 1, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(emil).unwrap().tapped);
    let s = resolve_top(&s);
    let fractals = tokens_named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 1);
    assert_eq!(plus_ones(&s, fractals[0]), 3);
    assert!(s.has_keyword(fractals[0], Keyword::Trample));
}

#[test]
fn environmental_scientist() {
    let s = Scenario::new()
        .hand(P0, &[ENVIRONMENTAL_SCIENTIST])
        .library(P0, &[SAVANNAH_LIONS, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENVIRONMENTAL_SCIENTIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Decline the search.
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert!(declined.player(P0).hand.is_empty());
    // Search: a basic land card into your hand.
    let s = option(&s, P0, 1);
    let forest = in_library(&s, P0, "Forest");
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn follow_the_lumarets() {
    let base = Scenario::new()
        .hand(P0, &[FOLLOW_THE_LUMARETS])
        .library(P0, &[SAVANNAH_LIONS, FOREST, OPT, BEAR_CUB, MOUNTAIN])
        .mana(P0, ManaType::Green, 2);
    // One creature or land card.
    let s = resolve_top(&cast(
        &base.clone().build(),
        P0,
        &FOLLOW_THE_LUMARETS,
        vec![],
        Payment::from_pool(),
    ));
    let lib = s.player(P0).library.clone();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lib[0], lib[1]],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only one without life gained"
    );
    let s = choose(&s, P0, vec![lib[0]]);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Mountain"
    );

    // Infusion: two.
    let s = gain_life_first(&base.build());
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOLLOW_THE_LUMARETS,
        vec![],
        Payment::from_pool(),
    ));
    let lib = s.player(P0).library.clone();
    let s = choose(&s, P0, vec![lib[0], lib[1]]);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn glorious_decay() {
    let rock = CardDefinition::artifact(OracleId::new("rock"), "Test Rock", "{1}");
    let base = Scenario::new()
        .permanent(P1, rock)
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .hand(P0, &[GLORIOUS_DECAY])
        .mana(P0, ManaType::Green, 2);
    let s = base.clone().build();
    let rock = s.find_on_battlefield_named(P1, "Test Rock").unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GLORIOUS_DECAY,
        vec![Target::Object(rock)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard_named(P1, "Test Rock").is_some());

    let s = base.clone().build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GLORIOUS_DECAY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    let s = base.build();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GLORIOUS_DECAY,
        vec![Target::Object(lions)],
        Payment::from_pool(),
        Some(2),
    ));
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn infirmary_healer() {
    let s = Scenario::new()
        .hand(P0, &[INFIRMARY_HEALER_STREAM_OF_LIFE])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFIRMARY_HEALER_STREAM_OF_LIFE,
        vec![],
        Payment::from_pool(),
    ));
    let cat = bf(&s, P0, &INFIRMARY_HEALER_STREAM_OF_LIFE);
    assert!(is_prepared(&s, cat));
    // Stream of Life, X = 3: target player gains 3.
    let copy = prepared_copy(&s, cat);
    let s = apply(
        &s,
        GameAction::cast(P0, copy)
            .targets(vec![Target::Player(P1)])
            .x(3)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 23);
    assert!(!is_prepared(&s, cat));
}

#[test]
fn lumarets_favor() {
    let base = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[LUMARETS_FAVOR])
        .mana(P0, ManaType::Green, 2);
    // No life gained: the cast trigger copies nothing.
    let s = base.clone().build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_all(&cast(
        &s,
        P0,
        &LUMARETS_FAVOR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(6));

    // Infusion: copied, and the copy may target another creature.
    let s = gain_life_first(&base.build());
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = cast(
        &s,
        P0,
        &LUMARETS_FAVOR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_all(&s);
    assert_eq!(s.toughness(bear), Some(6));
    assert_eq!(s.power(lions), Some(4));
    assert_eq!(s.toughness(lions), Some(5));
}

#[test]
fn mindful_biomancer() {
    let s = Scenario::new()
        .hand(P0, &[MINDFUL_BIOMANCER])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &MINDFUL_BIOMANCER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21);
    let dryad = bf(&s, P0, &MINDFUL_BIOMANCER);
    let s = resolve_top(&activate(&s, P0, dryad, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(dryad), Some(4));
    assert_eq!(s.toughness(dryad), Some(4));
    assert!(
        activate(&s, P0, dryad, 1, vec![], Payment::from_pool()).is_err(),
        "only once each turn"
    );
}

#[test]
fn noxious_newt() {
    let s = Scenario::new().battlefield(P0, &[NOXIOUS_NEWT]).build();
    let newt = bf(&s, P0, &NOXIOUS_NEWT);
    assert!(s.has_keyword(newt, Keyword::Deathtouch));
    let s = activate(&s, P0, newt, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn oracles_restoration() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ORACLES_RESTORATION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ORACLES_RESTORATION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn pestbrood_sloth() {
    let kill = CardDefinition::sorcery(OracleId::new("kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[PESTBROOD_SLOTH])
        .card_in_hand(P0, kill)
        .build();
    let sloth = bf(&s, P0, &PESTBROOD_SLOTH);
    assert!(s.has_keyword(sloth, Keyword::Reach));
    let card = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = resolve_all(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(sloth)],
            Payment::default(),
        )
        .unwrap(),
    );
    let pests = tokens_named(&s, P0, "Pest Token");
    assert_eq!(pests.len(), 2);
    assert_eq!(s.power(pests[0]), Some(1));
}

#[test]
fn planar_engineering() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, MOUNTAIN, ISLAND])
        .hand(P0, &[PLANAR_ENGINEERING])
        .library(
            P0,
            &[FOREST, SAVANNAH_LIONS, PLAINS, SWAMP, MOUNTAIN, FOREST],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let island = bf(&s, P0, &ISLAND);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLANAR_ENGINEERING,
        vec![],
        Payment::from_pool(),
    ));
    // Sacrifice two lands of your choice.
    let s = choose(&s, P0, vec![island, mountain]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    // Four basic land cards onto the battlefield tapped.
    let lands: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name != "Savannah Lions")
        .take(4)
        .collect();
    let s = choose(&s, P0, lands);
    let on_bf: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_land())
        .collect();
    assert_eq!(on_bf.len(), 5);
    assert_eq!(on_bf.iter().filter(|o| o.tapped).count(), 4);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn shopkeepers_bane() {
    let s = Scenario::new().battlefield(P0, &[SHOPKEEPERS_BANE]).build();
    let badger = bf(&s, P0, &SHOPKEEPERS_BANE);
    assert!(s.has_keyword(badger, Keyword::Trample));
    let s = attack(&to_attackers(&s), P0, &[badger], P1);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn snarl_song() {
    // Green, white and blue spent: three colors.
    let s = Scenario::new()
        .hand(P0, &[SNARL_SONG])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SNARL_SONG, vec![], Payment::from_pool()));
    let fractals = tokens_named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 2);
    for f in fractals {
        assert_eq!(s.power(f), Some(3));
    }
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn studious_first_year() {
    let s = Scenario::new()
        .hand(P0, &[STUDIOUS_FIRST_YEAR_RAMPANT_GROWTH])
        .library(P0, &[SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STUDIOUS_FIRST_YEAR_RAMPANT_GROWTH,
        vec![],
        Payment::from_pool(),
    ));
    let bear = bf(&s, P0, &STUDIOUS_FIRST_YEAR_RAMPANT_GROWTH);
    assert!(is_prepared(&s, bear));
    // Rampant Growth: a basic land onto the battlefield tapped.
    let s = resolve_top(&cast_prepared(&s, P0, bear, vec![], Payment::from_pool()).unwrap());
    let forest = in_library(&s, P0, "Forest");
    let s = choose(&s, P0, vec![forest]);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert!(!is_prepared(&s, bear));
}

#[test]
fn tenured_concocter() {
    // An opponent's spell targeting it: you may draw.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TENURED_CONCOCTER])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Red, 1)
        .build();
    let troll = bf(&s, P0, &TENURED_CONCOCTER);
    assert!(s.has_keyword(troll, Keyword::Vigilance));
    assert_eq!(s.power(troll), Some(4));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger");
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    // Your own spell doesn't trigger it. Infusion: +2/+0.
    let s = Scenario::new()
        .battlefield(P0, &[TENURED_CONCOCTER])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let troll = bf(&s, P0, &TENURED_CONCOCTER);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.power(troll), Some(7));
    let s = gain_life_first(&s);
    assert_eq!(s.power(troll), Some(9));
    assert_eq!(s.toughness(troll), Some(8));
}

#[test]
fn thornfist_striker() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNFIST_STRIKER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let elf = bf(&s, P0, &THORNFIST_STRIKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Trample));
    // Infusion: creatures you control get +1/+0 and have trample.
    let s = gain_life_first(&s);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(elf), Some(4));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(elf, Keyword::Trample));
    assert_eq!(s.power(lions), Some(2));
    assert!(!s.has_keyword(lions, Keyword::Trample));

    // Ward {1}: an opponent's spell is countered unless they pay.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THORNFIST_STRIKER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let elf = bf(&s, P0, &THORNFIST_STRIKER);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(elf)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward");
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    let s = resolve_all(&s);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.object(elf).unwrap().damage, 0);
}

#[test]
fn topiary_lecturer() {
    // {T}: add {G} equal to its power (1, then 3 with two counters).
    let s = Scenario::new().battlefield(P0, &[TOPIARY_LECTURER]).build();
    let elf = bf(&s, P0, &TOPIARY_LECTURER);
    let s = activate(&s, P0, elf, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let s = Scenario::new()
        .battlefield(P0, &[TOPIARY_LECTURER])
        .counters(P0, &TOPIARY_LECTURER, CounterKind::PlusOnePlusOne, 2)
        .build();
    let elf = bf(&s, P0, &TOPIARY_LECTURER);
    let s = activate(&s, P0, elf, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);

    // Increment: two mana spent is greater than its power 1.
    let s = Scenario::new()
        .battlefield(P0, &[TOPIARY_LECTURER])
        .hand(P0, &[OPT, BURROG_BARRAGE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let elf = bf(&s, P0, &TOPIARY_LECTURER);
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "one mana isn't greater than 1/2");
    let s = keep_all(&resolve_top(&s));
    let s = cast(
        &s,
        P0,
        &BURROG_BARRAGE,
        vec![Target::Object(elf)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, elf), 1);
}

#[test]
fn vastlands_scavenger() {
    let s = Scenario::new()
        .hand(P0, &[VASTLANDS_SCAVENGER_BIND_TO_LIFE])
        .library(
            P0,
            &[
                FOREST,
                SAVANNAH_LIONS,
                FOREST,
                SERRA_ANGEL,
                FOREST,
                FOREST,
                FOREST,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VASTLANDS_SCAVENGER_BIND_TO_LIFE,
        vec![],
        Payment::from_pool(),
    ));
    let bear = bf(&s, P0, &VASTLANDS_SCAVENGER_BIND_TO_LIFE);
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(is_prepared(&s, bear));
    // Bind to Life: mill seven, put a creature card from among them onto
    // the battlefield.
    let s = resolve_top(&cast_prepared(&s, P0, bear, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).library.len(), 1);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}
