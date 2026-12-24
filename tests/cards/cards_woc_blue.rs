//! Behaviour tests for the blue Wilds of Eldraine Commander (WOC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Archmage of Echoes: "Whenever you cast a Faerie or Wizard permanent spell,
/// copy it. (The copy becomes a token.)"
#[test]
fn archmage_of_echoes_copies_faerie_permanent_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_OF_ECHOES])
        .hand(P0, &[FAERIE_MISCREANT, GRIZZLY_BEARS, VIOLET_PALL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 5)
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    // Not a Faerie or Wizard.
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1);
    // A Faerie, but not a permanent spell.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let pall = cast(
        &s,
        P0,
        &VIOLET_PALL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(pall.stack.len(), 1);

    let s = cast(&s, P0, &FAERIE_MISCREANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    let both = s.find_all_on_battlefield(P0, &FAERIE_MISCREANT);
    assert_eq!(both.len(), 2);
    let tokens = both
        .iter()
        .filter(|id| s.object(**id).unwrap().card.is_token);
    assert_eq!(tokens.count(), 1, "the copy became a token");
}

/// Malleable Impostor: "You may have this creature enter as a copy of a
/// creature an opponent controls, except it's a Faerie Shapeshifter in
/// addition to its other types and it has flying."
#[test]
fn malleable_impostor_copies_an_opponents_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[ELVISH_VISIONARY])
        .hand(P0, &[MALLEABLE_IMPOSTOR])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .build();
    let theirs = bf(&s, P1, &ELVISH_VISIONARY);
    let mine = bf(&s, P0, &SERRA_ANGEL);
    let s = act(&s, GameAction::pass(P1));
    // Flash.
    let s = play(&s, P0, &MALLEABLE_IMPOSTOR, vec![]);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![mine]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature an opponent controls"
    );
    let copied = choose(&s, P0, vec![theirs]);
    let copy = bf(&copied, P0, &ELVISH_VISIONARY);
    let c = copied.characteristics(copy).unwrap();
    for t in ["Elf", "Shaman", "Faerie", "Shapeshifter"] {
        assert!(c.has_subtype(t), "{t}");
    }
    assert!(copied.has_keyword(copy, Keyword::Flying));
    assert!(!copied.has_keyword(copy, Keyword::Flash), "not copied");
    assert_eq!(pt(&copied, copy), (1, 1));
    // Ruling: the copied creature's enters ability triggers.
    let hand = copied.player(P0).hand.len();
    let copied = resolve_stack(&copied);
    assert_eq!(copied.player(P0).hand.len(), hand + 1);

    // Ruling: copying nothing, it's a 0/0 and dies.
    let declined = choose(&s, P0, vec![]);
    assert!(
        declined
            .find_in_graveyard(P0, &MALLEABLE_IMPOSTOR)
            .is_some()
    );
}

/// Misleading Signpost: "When this artifact enters during the declare
/// attackers step, you may reselect which player or permanent target
/// attacking creature is attacking."
#[test]
fn misleading_signpost_redirects_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .hand(P1, &[MISLEADING_SIGNPOST])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let ajani = bf(&s, P1, &AJANI_CALLER_OF_THE_PRIDE);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Planeswalker(ajani),
            }],
        )
        .build(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &MISLEADING_SIGNPOST, vec![]);
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bears)]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert!(
        !options.contains(&AttackTarget::Player(P0)),
        "it can't attack its controller"
    );
    let to_player = options
        .iter()
        .position(|o| *o == AttackTarget::Player(P1))
        .unwrap();
    let s = option(&s, P1, to_player);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}

/// Ruling: outside of the declare attackers step it doesn't trigger. "{T}:
/// Add {U}."
#[test]
fn misleading_signpost_makes_blue_mana() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MISLEADING_SIGNPOST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = play(&s, P0, &MISLEADING_SIGNPOST, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let sign = bf(&s, P0, &MISLEADING_SIGNPOST);
    let i = s
        .abilities_of(sign)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, sign, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Shadow Puppeteers attacking: P0 has it, a flying Faerie Miscreant and the
/// `extra` cards in hand; the Miscreant attacks and the trigger waits.
fn puppeteers_attack(extra: Option<CardDefinition>) -> (GameState, ObjectId) {
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHADOW_PUPPETEERS, FAERIE_MISCREANT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    if let Some(card) = extra {
        s = s.card_in_hand(P0, card);
    }
    let s = s.build();
    let miscreant = bf(&s, P0, &FAERIE_MISCREANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[miscreant, bears], P1);
    assert_eq!(s.stack.len(), 1, "Grizzly Bears don't fly");
    (s, miscreant)
}

/// Shadow Puppeteers: "When this creature enters, create two 1/1 black Faerie
/// Rogue creature tokens with flying."
#[test]
fn shadow_puppeteers_brings_two_faeries() {
    let (s, puppeteers) = cast_creature(&SHADOW_PUPPETEERS, "{6}{U}");
    let tokens: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != puppeteers)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(
        tokens
            .iter()
            .all(|t| pt(&s, *t) == (1, 1) && s.has_keyword(*t, Keyword::Flying))
    );
}

/// Shadow Puppeteers: "Whenever a creature you control with flying attacks,
/// you may have it become a red Dragon with base power and toughness 4/4 in
/// addition to its other colors and types until end of turn."
#[test]
fn shadow_puppeteers_makes_an_attacker_a_dragon() {
    let (s, miscreant) = puppeteers_attack(None);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(pt(&declined, miscreant), (1, 1));

    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, miscreant), (4, 4));
    let c = s.characteristics(miscreant).unwrap();
    assert!(c.has_subtype("Dragon") && c.has_subtype("Faerie") && c.has_subtype("Rogue"));
    assert!(c.colors.contains(&mana::Color::Red) && c.colors.contains(&mana::Color::Blue));
    assert!(s.has_keyword(miscreant, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(pt(&s, miscreant), (1, 1), "until end of turn");
}

/// Ruling: if it stops being a creature first, it only becomes red, and has
/// neither the Dragon type nor base power and toughness 4/4.
#[test]
fn shadow_puppeteers_noncreature_only_becomes_red() {
    let card = CardDefinition::instant(OracleId::new("test-petrify"), "Petrify", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Artifact],
                lose_types: vec![CardType::Creature],
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    );
    let (s, miscreant) = puppeteers_attack(Some(card));
    let petrify = s.player(P0).hand[0];
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            petrify,
            vec![Target::Object(miscreant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.is_creature(miscreant));
    let s = option(&resolve_top(&s), P0, 1);
    let c = s.characteristics(miscreant).unwrap();
    assert!(c.colors.contains(&mana::Color::Red));
    assert!(!c.has_subtype("Dragon"));
}
