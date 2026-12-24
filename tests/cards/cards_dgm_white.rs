//! Behaviour tests for the white Dragon's Maze (DGM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Populate (rule 701.36) -----

/// A 2/2 green Bear creature token.
fn bear_token() -> CardDefinition {
    CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2)
}

/// The creature tokens `p` controls, by name.
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .count()
}

/// Answers a pending populate choice by picking the token named `name`.
fn populate_choice(s: &GameState, name: &str) -> GameState {
    if let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    {
        let pick = candidates
            .iter()
            .copied()
            .find(|id| s.object(*id).is_some_and(|o| o.card.name == name))
            .expect("the token is a candidate");
        return choose(s, *player, vec![pick]);
    }
    s.clone()
}

#[test]
fn scion_of_vitu_ghazi_makes_and_copies_a_bird_when_cast_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[SCION_OF_VITU_GHAZI])
        .mana(P0, ManaType::White, 5)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &SCION_OF_VITU_GHAZI,
        vec![],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let s = populate_choice(&s, "Bird Token");
    assert_eq!(tokens_named(&s, P0, "Bird Token"), 2);
    // Put onto the battlefield from a graveyard instead, it makes nothing.
    let s = Scenario::new()
        .hand(P0, &[RISE_FROM_THE_GRAVE])
        .graveyard(P0, &[SCION_OF_VITU_GHAZI])
        .mana(P0, ManaType::Black, 5)
        .build();
    let scion = s.find_in_graveyard(P0, &SCION_OF_VITU_GHAZI).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &RISE_FROM_THE_GRAVE,
        vec![Target::Object(scion)],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P0, &SCION_OF_VITU_GHAZI).is_some());
    assert_eq!(tokens_named(&s, P0, "Bird Token"), 0);
}

#[test]
fn wake_the_reflections_copies_a_creature_token() {
    let s = Scenario::new()
        .hand(P0, &[WAKE_THE_REFLECTIONS])
        .permanent(P0, bear_token())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAKE_THE_REFLECTIONS,
        vec![],
        Payment::from_pool(),
    ));
    // Only a token can be copied, not the Grizzly Bears card.
    assert_eq!(tokens_named(&s, P0, "Bear Token"), 2);
    assert_eq!(s.creatures_controlled_by(P0).len(), 3);
}

// ----- Detain (rule 701.35) -----

/// Whether `who` (one of P1's creatures) is refused as an attacker on P1's
/// next turn.
fn cant_attack(s: &GameState, who: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: who,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn lyev_decree_detains_one_or_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LYEV_DECREE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 2)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LYEV_DECREE,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let one = resolve_top(&cast(
        &s,
        P0,
        &LYEV_DECREE,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(cant_attack(&one, theirs));
    assert!(!cant_attack(&one, elves));
    let two = resolve_top(&cast(
        &s,
        P0,
        &LYEV_DECREE,
        vec![Target::Object(theirs), Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert!(cant_attack(&two, theirs));
    assert!(cant_attack(&two, elves));
}

// ----- Battalion, multicolored lords, Gatekeepers and the rest -----

/// P0 has `card` and three more creatures (Grizzly Bears, Llanowar Elves,
/// Serra Angel), P1 a Grizzly Bears; `card` attacks with `others` of them.
/// Returns the state right after attackers are declared, and the attacker.
fn attack_with_others(card: &OracleId, others: usize, lands: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[card.clone(), GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL],
        )
        .battlefield(P0, lands)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let me = s.find_on_battlefield(P0, card).unwrap();
    let mut attackers = vec![me];
    for c in [GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL]
        .iter()
        .take(others)
    {
        attackers.push(s.find_on_battlefield(P0, c).unwrap());
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    (attack(&s, P0, &attackers, P1), me)
}

/// Chooses trigger targets when asked, then resolves until a decision or
/// the empty stack.
fn settle(s: &GameState, targets: Vec<Target>) -> GameState {
    let mut s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn boros_mastiff_gains_lifelink_with_battalion() {
    let (s, me) = attack_with_others(&BOROS_MASTIFF, 2, &[]);
    assert!(!s.has_keyword(me, Keyword::Lifelink));
    let s = settle(&s, vec![]);
    assert!(s.has_keyword(me, Keyword::Lifelink));
    // One other attacker isn't enough.
    let (s, me) = attack_with_others(&BOROS_MASTIFF, 1, &[]);
    assert!(s.stack.is_empty());
    assert!(!s.has_keyword(me, Keyword::Lifelink));
}

#[test]
fn boros_mastiff_lifelink_gains_life_from_combat_damage() {
    let (s, _) = attack_with_others(&BOROS_MASTIFF, 2, &[]);
    let s = settle(&s, vec![]);
    let life = s.player(P0).life;
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    // Only the Mastiff's own 2 damage gains life.
    assert_eq!(s.player(P0).life, life + 2);
}

#[test]
fn haazda_snare_squad_taps_a_creature_when_you_pay() {
    let (s, _) = attack_with_others(&HAAZDA_SNARE_SQUAD, 0, &[PLAINS]);
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = settle(&s, vec![Target::Object(theirs)]);
    // The player pays on resolution.
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    assert!(s.object(theirs).unwrap().tapped);
}

#[test]
fn haazda_snare_squad_does_nothing_when_you_decline() {
    let (s, _) = attack_with_others(&HAAZDA_SNARE_SQUAD, 0, &[PLAINS]);
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&s, vec![Target::Object(theirs)]);
    let s = pay(&s, P0, None);
    assert!(!s.object(theirs).unwrap().tapped);
}

#[test]
fn maze_sentinel_gives_vigilance_to_your_multicolored_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MAZE_SENTINEL, GHOR_CLAN_RAMPAGER, GRIZZLY_BEARS])
        .battlefield(P1, &[GHOR_CLAN_RAMPAGER])
        .build();
    let sentinel = s.find_on_battlefield(P0, &MAZE_SENTINEL).unwrap();
    let gold = s.find_on_battlefield(P0, &GHOR_CLAN_RAMPAGER).unwrap();
    let mono = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GHOR_CLAN_RAMPAGER).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Vigilance));
    assert!(s.has_keyword(gold, Keyword::Vigilance));
    assert!(!s.has_keyword(mono, Keyword::Vigilance));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
}

#[test]
fn renounce_the_guilds_has_each_player_sacrifice_a_multicolored_permanent() {
    let s = Scenario::new()
        .hand(P0, &[RENOUNCE_THE_GUILDS])
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[GHOR_CLAN_RAMPAGER, BOROS_ELITE, GRIZZLY_BEARS])
        .battlefield(P1, &[GHOR_CLAN_RAMPAGER, SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RENOUNCE_THE_GUILDS,
        vec![],
        Payment::from_pool(),
    ));
    // P0 has one multicolored permanent (Boros Elite is mono-white), P1 one:
    // nothing to choose.
    assert!(s.find_on_battlefield(P0, &GHOR_CLAN_RAMPAGER).is_none());
    assert!(s.find_on_battlefield(P1, &GHOR_CLAN_RAMPAGER).is_none());
    assert!(s.find_on_battlefield(P0, &BOROS_ELITE).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn renounce_the_guilds_lets_you_choose_among_several_and_works_with_none() {
    let s = Scenario::new()
        .hand(P0, &[RENOUNCE_THE_GUILDS])
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[GHOR_CLAN_RAMPAGER, GARRISON_SERGEANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = cast(&s, P0, &RENOUNCE_THE_GUILDS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let keep = s.find_on_battlefield(P0, &GARRISON_SERGEANT).unwrap();
    let rampager = s.find_on_battlefield(P0, &GHOR_CLAN_RAMPAGER);
    // The sacrifice decision is pending for P0 (two candidates).
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    assert!(rampager.is_some());
    let s = choose(&s, P0, vec![rampager.unwrap()]);
    assert!(s.find_on_battlefield(P0, &GHOR_CLAN_RAMPAGER).is_none());
    assert!(s.object(keep).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn riot_control_gains_life_per_opposing_creature_and_prevents_damage_to_you() {
    let s = Scenario::new()
        .hand(P0, &[RIOT_CONTROL, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, LLANOWAR_ELVES])
        .build();
    let life = s.player(P0).life;
    let s = resolve_top(&cast(&s, P0, &RIOT_CONTROL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, life + 3);
    // Damage to you is prevented, damage to your creatures isn't.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, life + 3);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn steeple_roc_flies_and_has_first_strike() {
    let s = Scenario::new().battlefield(P0, &[STEEPLE_ROC]).build();
    let roc = s.find_on_battlefield(P0, &STEEPLE_ROC).unwrap();
    assert!(s.has_keyword(roc, Keyword::Flying));
    assert!(s.has_keyword(roc, Keyword::FirstStrike));
}

/// Casts Sunspire Gatekeepers with `gates` Gates in play and resolves.
fn sunspire_with(gates: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SUNSPIRE_GATEKEEPERS])
        .mana(P0, ManaType::White, 4)
        .battlefield(P0, gates)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &SUNSPIRE_GATEKEEPERS,
        vec![],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn sunspire_gatekeepers_makes_a_knight_with_two_gates() {
    let s = sunspire_with(&[AZORIUS_GUILDGATE, BOROS_GUILDGATE]);
    let knights = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Knight Token")
        .count();
    assert_eq!(knights, 1);
    let knight = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    // One Gate isn't enough.
    let s = sunspire_with(&[AZORIUS_GUILDGATE]);
    assert!(s.permanents().all(|o| !o.card.is_token));
}
