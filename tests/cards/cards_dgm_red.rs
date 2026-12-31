//! Behaviour tests for the red Dragon's Maze (DGM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Helpers -----

/// P0's turn, in the declare attackers step with `P0`'s `mine` and `P1`'s
/// `theirs` on the battlefield (both libraries full).
fn at_attackers(mine: &[OracleId], theirs: &[OracleId], hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, mine)
        .battlefield(P1, theirs)
        .hand(P0, hand)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

// ----- Awe for the Guilds -----

#[test]
fn awe_for_the_guilds_stops_monocolored_creatures_blocking() {
    let s = Scenario::new()
        .hand(P0, &[AWE_FOR_THE_GUILDS])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, GHOR_CLAN_RAMPAGER, ORNITHOPTER])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let gold = s.find_on_battlefield(P1, &GHOR_CLAN_RAMPAGER).unwrap();
    let artifact = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let blocking = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[giant], P1);
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        })
    };
    // Without Awe the Bears may block.
    let without = blocking(&s);
    assert!(try_declare_blocks(&without, P1, &[(bears, giant)]).is_ok());
    let s = resolve_top(&cast(
        &s,
        P0,
        &AWE_FOR_THE_GUILDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = blocking(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(gold, giant)]).is_ok());
    // Colorless isn't monocolored.
    assert!(try_declare_blocks(&s, P1, &[(artifact, giant)]).is_ok());
}

// ----- Maze Rusher -----

#[test]
fn maze_rusher_gives_haste_to_your_multicolored_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[GHOR_CLAN_RAMPAGER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 5)
        .battlefield(P0, &[MAZE_RUSHER])
        .battlefield(P1, &[GHOR_CLAN_RAMPAGER])
        .build();
    let rusher = s.find_on_battlefield(P0, &MAZE_RUSHER).unwrap();
    assert!(s.has_keyword(rusher, Keyword::Haste));
    let theirs = s.find_on_battlefield(P1, &GHOR_CLAN_RAMPAGER).unwrap();
    assert!(!s.has_keyword(theirs, Keyword::Haste));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOR_CLAN_RAMPAGER,
        vec![],
        Payment::from_pool(),
    ));
    let gold = s.find_on_battlefield(P0, &GHOR_CLAN_RAMPAGER).unwrap();
    assert!(s.has_keyword(gold, Keyword::Haste));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Haste));
}

// ----- Punish the Enemy -----

#[test]
fn punish_the_enemy_hits_a_player_and_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[PUNISH_THE_ENEMY])
        .mana(P0, ManaType::Red, 5)
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &PUNISH_THE_ENEMY,
        vec![Target::Player(P1), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s1.player(P1).life, 17);
    assert!(s1.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // The first target can't be a creature.
    assert!(
        try_cast(
            &s,
            P0,
            &PUNISH_THE_ENEMY,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool(),
        )
        .is_err()
    );
}

#[test]
fn punish_the_enemy_still_deals_damage_to_the_legal_target() {
    let s = Scenario::new()
        .hand(P0, &[PUNISH_THE_ENEMY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 6)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &PUNISH_THE_ENEMY,
        vec![Target::Player(P1), Target::Object(bears)],
        Payment::from_pool(),
    );
    // Kill the creature in response: the player still takes 3.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Bloodrush and Pyrewild Shaman -----

/// P0 attacks with a Grizzly Bears and bloodrushes `card` (in hand, its
/// cost paid by tapping `lands`) onto it; returns the Bears.
fn bloodrush_onto_attacker(card: &OracleId, lands: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, lands)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(&s, hand_card, "Bloodrush");
    // Not before it attacks: "target attacking creature".
    assert!(
        activate(
            &s,
            P0,
            hand_card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hand_card,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, card).is_none());
    assert!(s.find_in_graveyard(P0, card).is_some());
    (s, bears)
}

#[test]
fn rubblebelt_maaka_bloodrushes_plus_three_plus_three() {
    let (s, bears) = bloodrush_onto_attacker(&RUBBLEBELT_MAAKA, &[MOUNTAIN]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let s = Scenario::new().battlefield(P0, &[RUBBLEBELT_MAAKA]).build();
    let me = s.find_on_battlefield(P0, &RUBBLEBELT_MAAKA).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(3)));
}

#[test]
fn pyrewild_shaman_bloodrushes_plus_three_plus_one() {
    let (s, bears) = bloodrush_onto_attacker(&PYREWILD_SHAMAN, &[MOUNTAIN, MOUNTAIN]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(3)));
}

/// P0 has a Pyrewild Shaman in the graveyard, a Mountain trio and a Grizzly
/// Bears that attacks; returns the state once the damage trigger waits for
/// the payment decision (or the stack is empty).
fn shaman_after_damage(attacker_deals_damage: bool, in_graveyard: bool) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8]);
    if in_graveyard {
        sc = sc.graveyard(P0, &[PYREWILD_SHAMAN]);
    } else {
        sc = sc.hand(P0, &[PYREWILD_SHAMAN]);
    }
    if !attacker_deals_damage {
        sc = sc.battlefield(P1, &[SERRA_ANGEL]);
    }
    let s = sc.build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // Blocked by the Angel, or unblocked.
    let s = if attacker_deals_damage {
        act(&s, GameAction::declare_blockers(P1, vec![]).build())
    } else {
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        block(&s, P1, angel, bears)
    };
    advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            })
        ) || s.turn.step == Step::PostcombatMain
    })
}

#[test]
fn pyrewild_shaman_returns_to_hand_when_you_pay_three_after_combat_damage() {
    let s = shaman_after_damage(true, true);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    let paid = pay(&s, P0, Some(Payment::tap(&lands)));
    assert!(paid.find_in_hand(P0, &PYREWILD_SHAMAN).is_some());
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_graveyard(P0, &PYREWILD_SHAMAN).is_some());
}

#[test]
fn pyrewild_shaman_does_not_trigger_from_hand_or_without_damage_to_a_player() {
    // In hand: no trigger.
    let s = shaman_after_damage(true, false);
    assert!(s.find_in_hand(P0, &PYREWILD_SHAMAN).is_some());
    assert_eq!(s.turn.step, Step::PostcombatMain);
    // In the graveyard but the attacker was blocked: no damage to a player.
    let s = shaman_after_damage(false, true);
    assert!(s.find_in_graveyard(P0, &PYREWILD_SHAMAN).is_some());
    assert_eq!(s.turn.step, Step::PostcombatMain);
}

// ----- Riot Piker -----

#[test]
fn riot_piker_must_attack_each_combat() {
    let s = at_attackers(&[RIOT_PIKER], &[], &[]);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let piker = s.find_on_battlefield(P0, &RIOT_PIKER).unwrap();
    assert!(s.has_keyword(piker, Keyword::FirstStrike));
    assert!(try_declare_attack(&s, P0, &[piker], P1).is_ok());
    // A creature without the requirement may stay home.
    let s = at_attackers(&[GRIZZLY_BEARS], &[], &[]);
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
}

// ----- Smelt-Ward Gatekeepers -----

/// Casts Smelt-Ward Gatekeepers with `gates` in play and targets P1's
/// Grizzly Bears if the trigger asks.
fn smelt_ward_with(gates: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[SMELT_WARD_GATEKEEPERS])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, gates)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &SMELT_WARD_GATEKEEPERS,
        vec![],
        Payment::from_pool(),
    ));
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    }
    (resolve_stack(&s), bears)
}

#[test]
fn smelt_ward_gatekeepers_steals_untaps_and_hastes_with_two_gates() {
    let (s, bears) = smelt_ward_with(&[AZORIUS_GUILDGATE, BOROS_GUILDGATE]);
    let o = s.object(bears).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
    // Back at the end of the turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

#[test]
fn smelt_ward_gatekeepers_does_nothing_with_one_gate() {
    let (s, bears) = smelt_ward_with(&[AZORIUS_GUILDGATE]);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert!(s.object(bears).unwrap().tapped);
}

/// The card a pending "you may cast that card" offers (rule 608.2g).
fn storm_offer(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected the offer to cast, got {other:?}"),
    }
}

/// Resolves the stack until it's empty or a decision is pending.
fn storm_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Possibility Storm: the spell cast from hand is exiled; cards are exiled
/// from the top of its caster's library until one shares a card type with
/// it, which may be cast free; then every card exiled with the Storm (the
/// first spell included) goes on the bottom of the library.
#[test]
fn possibility_storm_swaps_the_spell_for_one_sharing_a_card_type() {
    let s = Scenario::new()
        .battlefield(P0, &[POSSIBILITY_STORM])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[GRIZZLY_BEARS, SHOCK, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = storm_settle(&s);
    let shock = storm_offer(&s);
    assert_eq!(s.object(shock).unwrap().card.name, "Shock");
    let s = storm_settle(&cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(
        s.player(P1).life,
        18,
        "Shock dealt 2; the Bolt never resolved"
    );
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library.len(), 3);
    assert_eq!(library[0], "Forest");
    assert!(library.contains(&"Lightning Bolt".to_string()));
    assert!(library.contains(&"Grizzly Bears".to_string()));
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Shock")
    );
}

/// Possibility Storm ruling: with two Storms, the second finds the spell
/// already exiled and moved by the first; its controller still exiles
/// cards until one shares a card type with the spell as it last existed
/// on the stack (rules 608.2h, 113.7a).
#[test]
fn possibility_storm_judges_a_spell_already_gone_as_it_last_existed() {
    let s = Scenario::new()
        .battlefield(P0, &[POSSIBILITY_STORM, POSSIBILITY_STORM])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(
            P0,
            &[GRIZZLY_BEARS, SHOCK, HILL_GIANT, LIGHTNING_BOLT, FOREST],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = storm_settle(&s);
    assert_eq!(s.object(storm_offer(&s)).unwrap().card.name, "Shock");
    // Decline: the first Storm's cards go to the bottom.
    let s = storm_settle(&option(&s, P0, 0));
    let offered = storm_offer(&s);
    assert_eq!(
        s.object(offered).unwrap().card.name,
        "Lightning Bolt",
        "an instant, like the spell as it last existed"
    );
    let s = storm_settle(&option(&s, P0, 0));
    assert_eq!(
        s.player(P0).library.len(),
        6,
        "every card back in the library, the spell too"
    );
    assert_eq!(s.player(P1).life, 20);
}

/// Possibility Storm: a spell cast from anywhere but a hand (the card cast
/// this way) doesn't trigger it.
#[test]
fn possibility_storm_ignores_spells_not_cast_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[POSSIBILITY_STORM])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = storm_settle(&s);
    let shock = storm_offer(&s);
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    // Only the Shock on the stack: no new trigger.
    assert_eq!(s.stack.len(), 1);
}

/// A land card cast face down is a creature spell: the first creature card is
/// what shares a card type with it, not the first land (708.4, 608.2h).
#[test]
fn possibility_storm_judges_a_face_down_spell_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[POSSIBILITY_STORM])
        .hand(P0, &[ZOETIC_CAVERN])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cavern = s.find_in_hand(P0, &ZOETIC_CAVERN).unwrap();
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = storm_settle(&cast_from(&s, P0, cavern, vec![], morph).unwrap());
    let offered = storm_offer(&s);
    assert_eq!(s.object(offered).unwrap().card.name, "Grizzly Bears");
}
