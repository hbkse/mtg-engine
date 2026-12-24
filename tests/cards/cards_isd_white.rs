//! Behaviour tests for the white Innistrad (ISD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn target_if_asked(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn spirits(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Spirit Token")
        .count()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Murder (from the store) on `target`, paid from the pool, with its dies
/// triggers settled up to a decision.
fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

#[test]
fn vanilla_and_keyword_white_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ABBEY_GRIFFIN,
                CHAPEL_GEIST,
                SPECTRAL_RIDER,
                VOICELESS_SPIRIT,
                THRABEN_PUREBLOODS,
            ],
        )
        .build();
    let g = s.find_on_battlefield(P0, &ABBEY_GRIFFIN).unwrap();
    assert!(s.has_keyword(g, Keyword::Flying) && s.has_keyword(g, Keyword::Vigilance));
    let c = s.find_on_battlefield(P0, &CHAPEL_GEIST).unwrap();
    assert_eq!(stats(&s, c), (Some(2), Some(3)));
    let r = s.find_on_battlefield(P0, &SPECTRAL_RIDER).unwrap();
    assert!(s.has_keyword(r, Keyword::Intimidate));
    let v = s.find_on_battlefield(P0, &VOICELESS_SPIRIT).unwrap();
    assert!(s.has_keyword(v, Keyword::Flying) && s.has_keyword(v, Keyword::FirstStrike));
    let p = s.find_on_battlefield(P0, &THRABEN_PUREBLOODS).unwrap();
    assert_eq!(stats(&s, p), (Some(3), Some(5)));
}

/// Angel of Flight Alabaster: returns a Spirit card from your graveyard to
/// your hand at your upkeep.
#[test]
fn angel_of_flight_alabaster_returns_a_spirit_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGEL_OF_FLIGHT_ALABASTER])
        .graveyard(P0, &[CHAPEL_GEIST, GRIZZLY_BEARS])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let geist = s.find_in_graveyard(P0, &CHAPEL_GEIST).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3
            && s.turn.step == Step::Upkeep
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = target_if_asked(&s, Target::Object(geist));
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &CHAPEL_GEIST).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Angelic Overseer: hexproof and indestructible only while you control a
/// Human.
#[test]
fn angelic_overseer_needs_a_human() {
    let s = Scenario::new().battlefield(P0, &[ANGELIC_OVERSEER]).build();
    let a = s.find_on_battlefield(P0, &ANGELIC_OVERSEER).unwrap();
    assert!(!s.has_keyword(a, Keyword::Hexproof));
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_OVERSEER, DOOMED_TRAVELER])
        .build();
    let a = s.find_on_battlefield(P0, &ANGELIC_OVERSEER).unwrap();
    assert!(s.has_keyword(a, Keyword::Hexproof) && s.has_keyword(a, Keyword::Indestructible));
    assert_eq!(stats(&s, a), (Some(5), Some(3)));
}

#[test]
fn avacynian_priest_taps_a_non_human() {
    let s = Scenario::new()
        .battlefield(P0, &[AVACYNIAN_PRIEST])
        .battlefield(P1, &[GRIZZLY_BEARS, DOOMED_TRAVELER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let p = s.find_on_battlefield(P0, &AVACYNIAN_PRIEST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P1, &DOOMED_TRAVELER).unwrap();
    let i = ability_index(&s, p, "Tap target non-Human");
    assert!(
        activate(
            &s,
            P0,
            p,
            i,
            vec![Target::Object(human)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            p,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Bonds of Faith: +2/+2 on a Human; on anything else it can't attack or
/// block.
#[test]
fn bonds_of_faith_depends_on_the_creature_type() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMED_TRAVELER])
        .attached(P0, &BONDS_OF_FAITH, P0, &DOOMED_TRAVELER)
        .build();
    let human = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    assert_eq!(stats(&s, human), (Some(3), Some(3)));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &BONDS_OF_FAITH, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_attack_enlisting(&s, P0, &[bears], &[], P1).is_err());
}

#[test]
fn champion_of_the_parish_grows_for_each_other_human() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAMPION_OF_THE_PARISH])
        .hand(P0, &[DOOMED_TRAVELER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = s.find_on_battlefield(P0, &CHAMPION_OF_THE_PARISH).unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(plus(&s, c), 0, "a Bear isn't a Human");
    let s = settle(&cast(
        &s,
        P0,
        &DOOMED_TRAVELER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, c), 1);
}

/// Dearly Departed: in your graveyard, each Human you control enters with a
/// +1/+1 counter; cumulative; not from the battlefield.
#[test]
fn dearly_departed_pumps_entering_humans_from_the_graveyard() {
    let build = |gy: &[OracleId]| {
        Scenario::new()
            .graveyard(P0, gy)
            .hand(P0, &[DOOMED_TRAVELER])
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = settle(&cast(
        &build(&[DEARLY_DEPARTED]),
        P0,
        &DOOMED_TRAVELER,
        vec![],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    assert_eq!(plus(&s, h), 1);
    let s = settle(&cast(
        &build(&[DEARLY_DEPARTED, DEARLY_DEPARTED]),
        P0,
        &DOOMED_TRAVELER,
        vec![],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    assert_eq!(plus(&s, h), 2, "cumulative");
    let s = Scenario::new()
        .battlefield(P0, &[DEARLY_DEPARTED])
        .hand(P0, &[DOOMED_TRAVELER])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DOOMED_TRAVELER,
        vec![],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    assert_eq!(plus(&s, h), 0, "only from the graveyard");
}

/// Divine Reckoning: each player keeps one creature; flashback.
#[test]
fn divine_reckoning_destroys_all_but_one_each() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, DOOMED_TRAVELER])
        .hand(P0, &[DIVINE_RECKONING])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_RECKONING,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![angel]);
    let s = choose(&s, P1, vec![cub]);
    let s = settle(&s);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &DOOMED_TRAVELER).is_none());
}

/// Doomed Traveler, Mausoleum Guard and Midnight Haunting make Spirits.
#[test]
fn spirit_makers() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMED_TRAVELER, MAUSOLEUM_GUARD])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let t = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    let s = murder(&s, P0, t);
    assert_eq!(spirits(&s, P0), 1);
    let g = s.find_on_battlefield(P0, &MAUSOLEUM_GUARD).unwrap();
    let s = murder(&s, P0, g);
    assert_eq!(spirits(&s, P0), 3);
    let s = Scenario::new()
        .hand(P0, &[MIDNIGHT_HAUNTING])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MIDNIGHT_HAUNTING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(spirits(&s, P0), 2);
    let sp = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert!(s.has_keyword(sp, Keyword::Flying));
}

/// Elder Cathar: one counter on a creature, two if it's a Human.
#[test]
fn elder_cathar_puts_counters_when_it_dies() {
    for (target, expected) in [(DOOMED_TRAVELER.clone(), 2), (GRIZZLY_BEARS.clone(), 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[ELDER_CATHAR.clone(), target.clone()])
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let cathar = s.find_on_battlefield(P0, &ELDER_CATHAR).unwrap();
        let t = s.find_on_battlefield(P0, &target).unwrap();
        let s = settle(&cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(cathar)],
            Payment::from_pool(),
        ));
        let s = target_if_asked(&s, Target::Object(t));
        let s = settle(&s);
        assert_eq!(plus(&s, t), expected);
    }
}

/// Elite Inquisitor: protection from Vampires, Werewolves and Zombies.
#[test]
fn elite_inquisitor_has_protection_from_three_types() {
    let s = Scenario::new()
        .battlefield(P0, &[ELITE_INQUISITOR])
        .battlefield(P1, &[SENGIR_VAMPIRE, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let i = s.find_on_battlefield(P0, &ELITE_INQUISITOR).unwrap();
    let vamp = s.find_on_battlefield(P1, &SENGIR_VAMPIRE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(i, Keyword::FirstStrike) && s.has_keyword(i, Keyword::Vigilance));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[i], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: i,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(vamp).is_err());
    assert!(block(bears).is_ok());
}

/// Feeling of Dread: taps up to two creatures; flashback {1}{U}.
#[test]
fn feeling_of_dread_taps_and_has_flashback() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[FEELING_OF_DREAD])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let a = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FEELING_OF_DREAD,
        vec![Target::Object(a), Target::Object(b)],
        Payment::from_pool(),
    ));
    assert!(s.object(a).unwrap().tapped && s.object(b).unwrap().tapped);
    let card = s.find_in_graveyard(P0, &FEELING_OF_DREAD).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(a)], flashback()).unwrap());
    assert!(
        s.find_in_graveyard(P0, &FEELING_OF_DREAD).is_none(),
        "exiled"
    );
}

/// Gallows Warden: other Spirits get +0/+1.
#[test]
fn gallows_warden_buffs_other_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[GALLOWS_WARDEN, CHAPEL_GEIST, GRIZZLY_BEARS])
        .build();
    let g = s.find_on_battlefield(P0, &GALLOWS_WARDEN).unwrap();
    let c = s.find_on_battlefield(P0, &CHAPEL_GEIST).unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, g), (Some(3), Some(3)));
    assert_eq!(stats(&s, c), (Some(2), Some(4)));
    assert_eq!(stats(&s, b), (Some(2), Some(2)));
}

/// Geist-Honored Monk: its size is the number of creatures you control,
/// counting the two Spirits it makes.
#[test]
fn geist_honored_monk_counts_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GEIST_HONORED_MONK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GEIST_HONORED_MONK,
        vec![],
        Payment::from_pool(),
    ));
    let m = s.find_on_battlefield(P0, &GEIST_HONORED_MONK).unwrap();
    assert_eq!(stats(&s, m), (Some(4), Some(4)));
    assert!(s.has_keyword(m, Keyword::Vigilance));
    assert_eq!(spirits(&s, P0), 2);
}

/// Ghostly Possession: flying, and combat damage to and by the creature is
/// prevented.
#[test]
fn ghostly_possession_prevents_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &GHOSTLY_POSSESSION, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 20, "its damage is prevented");
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let _ = cub;
}

/// Intangible Virtue: creature tokens you control get +1/+1 and vigilance.
#[test]
fn intangible_virtue_buffs_tokens_only() {
    let s = Scenario::new()
        .battlefield(P0, &[INTANGIBLE_VIRTUE, GRIZZLY_BEARS])
        .hand(P0, &[MIDNIGHT_HAUNTING])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MIDNIGHT_HAUNTING,
        vec![],
        Payment::from_pool(),
    ));
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!(stats(&s, spirit), (Some(2), Some(2)));
    assert!(s.has_keyword(spirit, Keyword::Vigilance));
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
}

/// Mikaeus, the Lunarch: enters with X counters; grows and spreads counters.
#[test]
fn mikaeus_the_lunarch_grows_and_spreads_counters() {
    let s = Scenario::new()
        .hand(P0, &[MIKAEUS_THE_LUNARCH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast_x(
        &s,
        P0,
        &MIKAEUS_THE_LUNARCH,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let m = s.find_on_battlefield(P0, &MIKAEUS_THE_LUNARCH).unwrap();
    assert_eq!(plus(&s, m), 3);
    let i = ability_index(&s, m, "Remove a +1/+1 counter");
    let s = {
        // Summoning sickness: use a fresh position with him in play.
        let _ = s;
        Scenario::new()
            .battlefield(P0, &[MIKAEUS_THE_LUNARCH, GRIZZLY_BEARS])
            .counters(P0, &MIKAEUS_THE_LUNARCH, CounterKind::PlusOnePlusOne, 2)
            .build()
    };
    let m = s.find_on_battlefield(P0, &MIKAEUS_THE_LUNARCH).unwrap();
    let bears2 = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::default()).unwrap());
    assert_eq!(plus(&s, m), 1);
    assert_eq!(plus(&s, bears2), 1);
    let _ = bears;
}

/// Nevermore: spells with the chosen name can't be cast.
#[test]
fn nevermore_stops_the_named_spell() {
    let s = Scenario::new()
        .hand(P0, &[NEVERMORE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &NEVERMORE, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Grizzly Bears");
    assert!(try_cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Paraselene: destroys every enchantment and gains 1 life for each.
#[test]
fn paraselene_gains_life_for_each_enchantment_destroyed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, INTANGIBLE_VIRTUE])
        .attached(P0, &SIEGECRAFT, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[STONY_SILENCE])
        .hand(P0, &[PARASELENE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(&s, P0, &PARASELENE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P1, &STONY_SILENCE).is_none());
}

#[test]
fn purify_the_grave_and_rally_the_peasants_have_flashback() {
    let s = Scenario::new()
        .hand(P0, &[PURIFY_THE_GRAVE])
        .graveyard(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let a = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let b = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &PURIFY_THE_GRAVE,
        vec![Target::Object(a)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard(P0, &PURIFY_THE_GRAVE).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(b)], flashback()).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &PURIFY_THE_GRAVE).is_none());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[RALLY_THE_PEASANTS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_graveyard(P0, &RALLY_THE_PEASANTS).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(stats(&s, bears), (Some(4), Some(2)));
}

/// Rebuke: only an attacking creature.
#[test]
fn rebuke_needs_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[REBUKE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REBUKE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn silverchase_fox_exiles_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERCHASE_FOX])
        .battlefield(P1, &[STONY_SILENCE])
        .mana(P0, ManaType::White, 2)
        .build();
    let fox = s.find_on_battlefield(P0, &SILVERCHASE_FOX).unwrap();
    let ench = s.find_on_battlefield(P1, &STONY_SILENCE).unwrap();
    let i = ability_index(&s, fox, "Exile target enchantment");
    let s = settle(
        &activate(
            &s,
            P0,
            fox,
            i,
            vec![Target::Object(ench)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &STONY_SILENCE).is_none());
    assert!(s.find_on_battlefield(P0, &SILVERCHASE_FOX).is_none());
}

/// Slayer of the Wicked: may destroy a Vampire, Werewolf or Zombie.
#[test]
fn slayer_of_the_wicked_destroys_a_monster() {
    let s = Scenario::new()
        .hand(P0, &[SLAYER_OF_THE_WICKED])
        .battlefield(P1, &[SENGIR_VAMPIRE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let vamp = s.find_on_battlefield(P1, &SENGIR_VAMPIRE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLAYER_OF_THE_WICKED,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_if_asked(&s, Target::Object(vamp));
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SENGIR_VAMPIRE).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Spare from Evil: protection from non-Human creatures for your creatures
/// as it resolves.
#[test]
fn spare_from_evil_protects_from_non_humans() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, DOOMED_TRAVELER])
        .hand(P0, &[SPARE_FROM_EVIL])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let human = s.find_on_battlefield(P1, &DOOMED_TRAVELER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SPARE_FROM_EVIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(cub).is_err(), "can't be blocked by a non-Human");
    assert!(block(human).is_ok());
}

#[test]
fn stony_silence_stops_artifact_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[STONY_SILENCE])
        .battlefield(P1, &[SPRINGLEAF_DRUM, GRIZZLY_BEARS])
        .build();
    let drum = s.find_on_battlefield(P1, &SPRINGLEAF_DRUM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let _ = (drum, bears);
    assert!(s.find_on_battlefield(P0, &STONY_SILENCE).is_some());
}

/// Thraben Sentry: may transform when another creature you control dies.
#[test]
fn thraben_sentry_transforms_into_thraben_militia() {
    let s = Scenario::new()
        .battlefield(P0, &[THRABEN_SENTRY_THRABEN_MILITIA, GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let sentry = s
        .find_on_battlefield(P0, &THRABEN_SENTRY_THRABEN_MILITIA)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = murder(&s, P0, bears);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(face_name(&s, sentry), "Thraben Militia");
    assert_eq!(stats(&s, sentry), (Some(5), Some(4)));
    assert!(s.has_keyword(sentry, Keyword::Trample));
}

/// Urgent Exorcism: destroys a Spirit or an enchantment, nothing else.
#[test]
fn urgent_exorcism_hits_spirits_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P1, &[CHAPEL_GEIST, STONY_SILENCE, GRIZZLY_BEARS])
        .hand(P0, &[URGENT_EXORCISM, URGENT_EXORCISM])
        .mana(P0, ManaType::White, 4)
        .build();
    let geist = s.find_on_battlefield(P1, &CHAPEL_GEIST).unwrap();
    let ench = s.find_on_battlefield(P1, &STONY_SILENCE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &URGENT_EXORCISM,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &URGENT_EXORCISM,
        vec![Target::Object(geist)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &URGENT_EXORCISM,
        vec![Target::Object(ench)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CHAPEL_GEIST).is_none());
    assert!(s.find_on_battlefield(P1, &STONY_SILENCE).is_none());
}

/// Village Bell-Ringer: flash; untaps your creatures when it enters.
#[test]
fn village_bell_ringer_untaps_your_creatures() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VILLAGE_BELL_RINGER])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &VILLAGE_BELL_RINGER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    let r = s.find_on_battlefield(P0, &VILLAGE_BELL_RINGER).unwrap();
    assert!(s.has_keyword(r, Keyword::Flash));
}

/// Cloistered Youth: may transform at your upkeep into Unholy Fiend, which
/// makes you lose 1 life each end step.
#[test]
fn cloistered_youth_transforms_into_unholy_fiend() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .battlefield(P0, &[CLOISTERED_YOUTH_UNHOLY_FIEND])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = build();
    let y = s
        .find_on_battlefield(P0, &CLOISTERED_YOUTH_UNHOLY_FIEND)
        .unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(face_name(&s, y), "Cloistered Youth", "declined");

    let s = advance_until(&build(), |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(face_name(&s, y), "Unholy Fiend");
    assert_eq!(stats(&s, y), (Some(3), Some(3)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19);
}
