//! Behaviour tests for the black New Phyrexia (NPH) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Enslave: "You control enchanted creature." "At the beginning of your
/// upkeep, enchanted creature deals 1 damage to its owner." The stolen
/// creature hurts the player who owns it.
#[test]
fn enslave_steals_and_hurts_the_owner() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ENSLAVE])
        .mana(P0, ManaType::Black, 6)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENSLAVE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn life_payment(n: u32) -> Payment {
    Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    }
}

/// Blind Zealot: "Intimidate. Whenever this creature deals combat damage to a
/// player, you may sacrifice it. If you do, destroy target creature that
/// player controls." The target is chosen as the trigger goes on the stack,
/// the sacrifice on resolution.
#[test]
fn blind_zealot_sacrifices_to_destroy_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIND_ZEALOT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let zealot = s.find_on_battlefield(P0, &BLIND_ZEALOT).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(zealot, Keyword::Intimidate));
    // A nonblack, nonartifact creature can't block it.
    let a = attack(&to_declare_attackers(&s), P0, &[zealot], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(giant, zealot)]).is_err());
    // Unblocked (P1's creature is the only target; it gets chosen).
    let s = Scenario::new()
        .battlefield(P0, &[BLIND_ZEALOT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let a = attack(&to_declare_attackers(&s), P0, &[zealot], P1);
    let t = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let t = resolve_top(&choose_targets(&t, P0, vec![Target::Object(giant)]));
    let yes = settle(&choose(&t, P0, vec![zealot]));
    assert!(yes.find_on_battlefield(P0, &BLIND_ZEALOT).is_none());
    assert!(yes.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(yes.player(P1).life, 18);
    let no = settle(&choose(&t, P0, vec![]));
    assert!(no.find_on_battlefield(P0, &BLIND_ZEALOT).is_some());
    assert!(no.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Caress of Phyrexia: "Target player draws three cards, loses 3 life, and
/// gets three poison counters."
#[test]
fn caress_of_phyrexia_draws_drains_and_poisons() {
    let s = Scenario::new()
        .hand(P0, &[CARESS_OF_PHYREXIA])
        .library(P1, &[ISLAND, FOREST, ISLAND, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CARESS_OF_PHYREXIA,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).hand.len(), 3);
    assert_eq!(c.player(P1).life, 17);
    assert_eq!(c.player(P1).poison(), 3);
    assert_eq!(c.player(P0).life, 20);
}

/// Dementia Bat: "Flying. {4}{B}, Sacrifice this creature: Target player
/// discards two cards."
#[test]
fn dementia_bat_sacrifices_to_make_a_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMENTIA_BAT])
        .hand(P1, &[SHOCK, ISLAND, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bat = s.find_on_battlefield(P0, &DEMENTIA_BAT).unwrap();
    assert!(s.has_keyword(bat, Keyword::Flying));
    let i = ability_index(&s, bat, "discards two");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            bat,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P0, &DEMENTIA_BAT).is_none());
    let a = c.find_in_hand(P1, &ISLAND).unwrap();
    let b = c.find_in_hand(P1, &FOREST).unwrap();
    let c = settle(&choose(&c, P1, vec![a, b]));
    assert_eq!(c.player(P1).hand.len(), 1);
}

/// Dismember: "({B/P} can be paid with either {B} or 2 life.) Target creature
/// gets -5/-5 until end of turn." Its mana value is always 3.
#[test]
fn dismember_shrinks_by_five_for_life() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[DISMEMBER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &DISMEMBER,
        vec![Target::Object(angel)],
        life_payment(2),
    )));
    assert_eq!(c.player(P0).life, 16);
    assert!(c.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(c.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let both_mana = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DISMEMBER])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let g2 = both_mana.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = settle(&resolve_top(&cast(
        &both_mana,
        P0,
        &DISMEMBER,
        vec![Target::Object(g2)],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P0).life, 20, "paid with mana");
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let _ = giant;
}

/// Entomber Exarch: "choose one — Return target creature card from your
/// graveyard to your hand; or target opponent reveals their hand, you choose a
/// noncreature card from it, and that player discards it."
#[test]
fn entomber_exarch_returns_a_creature_or_strips_a_noncreature() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ENTOMBER_EXARCH])
            .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
            .hand(P1, &[HILL_GIANT, SHOCK, ISLAND])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ENTOMBER_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 0);
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert!(c.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ENTOMBER_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 1);
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    // The Giant is a creature card: only Shock and Island can be chosen.
    let giant = c.find_in_hand(P1, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let island = c.find_in_hand(P1, &ISLAND).unwrap();
    let c = settle(&choose(&c, P0, vec![island]));
    assert!(c.find_in_hand(P1, &ISLAND).is_none());
    assert!(c.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(c.player(P1).hand.len(), 2);
}

/// Geth's Verdict: "Target player sacrifices a creature of their choice and
/// loses 1 life." Ruling: they lose the life even with no creature.
#[test]
fn geths_verdict_sacrifices_and_drains() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GETHS_VERDICT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GETHS_VERDICT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let c = settle(&choose(&c, P1, vec![bears]));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(c.player(P1).life, 19);
    let s = Scenario::new()
        .hand(P0, &[GETHS_VERDICT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GETHS_VERDICT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).life, 19);
}

/// Glistening Oil: "Enchant creature. Enchanted creature has infect. At the
/// beginning of your upkeep, put a -1/-1 counter on enchanted creature. When
/// this Aura is put into a graveyard from the battlefield, return it to its
/// owner's hand."
#[test]
fn glistening_oil_gives_infect_wears_it_down_and_returns() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &GLISTENING_OIL, P0, &HILL_GIANT)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Infect));
    let c = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let c = resolve_top(&c);
    assert_eq!(
        c.object(giant)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!((c.power(giant), c.toughness(giant)), (Some(2), Some(2)));
}

/// Glistening Oil returns to its owner's hand however it goes to the
/// graveyard (here, the enchanted creature dies).
#[test]
fn glistening_oil_returns_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &GLISTENING_OIL, P1, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(c.find_in_hand(P0, &GLISTENING_OIL).is_some());
}

/// Grim Affliction: "Put a -1/-1 counter on target creature, then
/// proliferate." Ruling: it can proliferate the creature it just hit.
#[test]
fn grim_affliction_counters_then_proliferates() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRIM_AFFLICTION])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GRIM_AFFLICTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Object(giant)]);
    assert_eq!(
        c.object(giant)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Ichor Explosion: "As an additional cost to cast this spell, sacrifice a
/// creature. All creatures get -X/-X until end of turn, where X is the
/// sacrificed creature's power."
#[test]
fn ichor_explosion_shrinks_everything_by_the_sacrificed_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[ICHOR_EXPLOSION])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &ICHOR_EXPLOSION,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(giant)],
            ..Payment::from_pool()
        },
    )));
    assert!(c.find_on_battlefield(P0, &HILL_GIANT).is_none());
    // -3/-3: both Bears die, the Angel survives as a 1/1.
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!((c.power(angel), c.toughness(angel)), (Some(1), Some(1)));
    // Without a creature to sacrifice it can't be cast.
    let s = Scenario::new()
        .hand(P0, &[ICHOR_EXPLOSION])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    assert!(try_cast(&s, P0, &ICHOR_EXPLOSION, vec![], Payment::from_pool()).is_err());
}

/// Life's Finale: "Destroy all creatures, then search target opponent's
/// library for up to three creature cards and put them into their graveyard.
/// Then that player shuffles."
#[test]
fn lifes_finale_wipes_and_mills_three_creatures_from_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIFES_FINALE])
        .library(
            P1,
            &[
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                HILL_GIANT,
                SHOCK,
                ISLAND,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &LIFES_FINALE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let picks = [
        find_in_library(&c, P1, &SERRA_ANGEL).unwrap(),
        find_in_library(&c, P1, &GRIZZLY_BEARS).unwrap(),
        find_in_library(&c, P1, &HILL_GIANT).unwrap(),
    ];
    let c = settle(&choose(&c, P0, picks.to_vec()));
    // The destroyed Giant plus three found creatures.
    assert_eq!(c.player(P1).graveyard.len(), 4);
    assert_eq!(c.player(P1).library.len(), 3);
    assert!(find_in_library(&c, P1, &SHOCK).is_some());
}

/// Mortis Dogs: "Whenever this creature attacks, it gets +2/+0 until end of
/// turn. When this creature dies, target player loses life equal to its
/// power." Ruling: its power as it last existed.
#[test]
fn mortis_dogs_drain_for_their_last_power() {
    let s = Scenario::new()
        .battlefield(P0, &[MORTIS_DOGS, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let dogs = s.find_on_battlefield(P0, &MORTIS_DOGS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    // Dying without attacking: 2.
    let plain = Scenario::new()
        .battlefield(P0, &[MORTIS_DOGS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let d2 = plain.find_on_battlefield(P0, &MORTIS_DOGS).unwrap();
    let c = resolve_top(&cast(
        &plain,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(d2)],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = settle(&c);
    assert_eq!(c.player(P1).life, 18);
    // Attacking, it's a 4/2 when it dies.
    let a = attack(&to_declare_attackers(&s), P0, &[dogs], P1);
    let a = resolve_top(&a);
    assert_eq!(a.power(dogs), Some(4));
    let c = resolve_top(&cast(
        &a,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(dogs)],
        Payment::tap(&[mountain]),
    ));
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = settle(&c);
    assert_eq!(c.player(P1).life, 16);
}

/// Parasitic Implant: "Enchant creature. At the beginning of your upkeep,
/// enchanted creature's controller sacrifices it and you create a 1/1
/// colorless Phyrexian Myr artifact creature token." You control the token
/// even when someone else controlled the creature.
#[test]
fn parasitic_implant_sacrifices_the_creature_and_makes_a_myr() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PARASITIC_IMPLANT, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let c = settle(&c);
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(c.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let token = c
        .battlefield
        .iter()
        .copied()
        .find(|id| c.object(*id).unwrap().card.is_token)
        .expect("a Myr");
    assert_eq!(c.object(token).unwrap().controller, P0);
    let ch = c.characteristics(token).unwrap();
    assert!(ch.has_subtype("Phyrexian") && ch.has_subtype("Myr"));
    assert!(ch.has_type(CardType::Artifact));
    assert_eq!((c.power(token), c.toughness(token)), (Some(1), Some(1)));
}

/// Pith Driller: "When this creature enters, put a -1/-1 counter on target
/// creature." Ruling: it's mandatory, so alone it targets itself.
#[test]
fn pith_driller_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[PITH_DRILLER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(&s, P0, &PITH_DRILLER, vec![], life_payment(1)));
    assert_eq!(c.player(P0).life, 18);
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(giant)]));
    assert_eq!(
        c.object(giant)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    // Alone, it must target itself.
    let s = Scenario::new()
        .hand(P0, &[PITH_DRILLER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = resolve_top(&cast(&s, P0, &PITH_DRILLER, vec![], Payment::from_pool()));
    let driller = c.find_on_battlefield(P0, &PITH_DRILLER).unwrap();
    let c = if c.pending.is_some() {
        choose_targets(&c, P0, vec![Target::Object(driller)])
    } else {
        c
    };
    let c = settle(&c);
    assert_eq!(
        c.object(driller)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert!(
        c.characteristics(driller)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

/// Postmortem Lunge: "Return target creature card with mana value X from your
/// graveyard to the battlefield. It gains haste. Exile it at the beginning of
/// the next end step."
#[test]
fn postmortem_lunge_returns_a_creature_with_haste_then_exiles_it() {
    let s = Scenario::new()
        .hand(P0, &[POSTMORTEM_LUNGE])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    // The mana value must equal X.
    assert!(
        cast_x_result(&s, vec![Target::Object(bears)], 4).is_err(),
        "Grizzly Bears has mana value 2, not 4"
    );
    let c = cast_x_result(&s, vec![Target::Object(giant)], 4).unwrap();
    assert_eq!(c.player(P0).life, 18);
    let c = resolve_top(&c);
    let back = c.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(c.has_keyword(back, Keyword::Haste));
    let end = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let end = settle(&end);
    assert!(end.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(end.find_in_graveyard(P0, &HILL_GIANT).is_none());
    assert_eq!(end.exile.len(), 1);
}

fn cast_x_result(s: &GameState, targets: Vec<Target>, x: u32) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &POSTMORTEM_LUNGE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(life_payment(1))
            .x(x)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Reaper of Sheoldred: "Infect. Whenever a source deals damage to this
/// creature, that source's controller gets a poison counter." One counter per
/// source, not per point of damage.
#[test]
fn reaper_of_sheoldred_poisons_whoever_hurts_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[REAPER_OF_SHEOLDRED])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let reaper = s.find_on_battlefield(P0, &REAPER_OF_SHEOLDRED).unwrap();
    assert!(s.has_keyword(reaper, Keyword::Infect));
    let c = settle(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(reaper)],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P1).poison(), 1);
    assert_eq!(c.player(P0).poison(), 0);
}

/// Sheoldred, Whispering One: "Swampwalk. At the beginning of your upkeep,
/// return target creature card from your graveyard to the battlefield."
#[test]
fn sheoldred_reanimates_at_your_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SHEOLDRED_WHISPERING_ONE])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let sheoldred = s
        .find_on_battlefield(P0, &SHEOLDRED_WHISPERING_ONE)
        .unwrap();
    assert!(s.has_keyword(sheoldred, Keyword::Swampwalk));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let c = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    // Only a creature card in your own graveyard.
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Sheoldred: "At the beginning of each opponent's upkeep, that player
/// sacrifices a creature of their choice."
#[test]
fn sheoldred_makes_the_opponent_sacrifice_at_their_upkeep() {
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::End)
        .battlefield(P0, &[SHEOLDRED_WHISPERING_ONE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P1 && !s.stack.is_empty()
    });
    let c = settle(&c);
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        c.find_on_battlefield(P0, &SHEOLDRED_WHISPERING_ONE)
            .is_some()
    );
}

/// Surgical Extraction: "Choose target card in a graveyard other than a basic
/// land card. Search its owner's graveyard, hand, and library for any number of
/// cards with the same name and exile them. Then that player shuffles."
#[test]
fn surgical_extraction_exiles_every_copy_from_every_zone() {
    let s = Scenario::new()
        .hand(P0, &[SURGICAL_EXTRACTION])
        .graveyard(P1, &[GRIZZLY_BEARS, ISLAND])
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .library(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_graveyard(P1, &ISLAND).unwrap();
    // A basic land card isn't a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &SURGICAL_EXTRACTION,
            vec![Target::Object(island)],
            life_payment(1)
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &SURGICAL_EXTRACTION,
        vec![Target::Object(bears)],
        life_payment(1),
    ));
    assert_eq!(c.player(P0).life, 18);
    let from_hand = c.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let from_library = find_in_library(&c, P1, &GRIZZLY_BEARS).unwrap();
    let c = settle(&choose(&c, P0, vec![bears, from_hand, from_library]));
    assert_eq!(c.exile.len(), 3);
    assert!(c.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&c, P1, &GRIZZLY_BEARS).is_none());
    // The other player's own copy isn't touched (only the owner's zones).
    assert!(c.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Toxic Nim: "Infect. {B}: Regenerate this creature."
#[test]
fn toxic_nim_regenerates_and_poisons() {
    let s = Scenario::new()
        .battlefield(P0, &[TOXIC_NIM])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let nim = s.find_on_battlefield(P0, &TOXIC_NIM).unwrap();
    assert!(s.has_keyword(nim, Keyword::Infect));
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(nim)],
        Payment::from_pool(),
    );
    let i = ability_index(&shock, nim, "Regenerate");
    let c = resolve_top(&activate(&shock, P0, nim, i, vec![], Payment::from_pool()).unwrap());
    let c = settle(&resolve_top(&c));
    assert!(c.find_on_battlefield(P0, &TOXIC_NIM).is_some());
    assert_eq!(hit_unblocked(&s, nim).player(P1).poison(), 4);
}

/// Vault Skirge: "Flying, lifelink", castable with {B} or 2 life.
#[test]
fn vault_skirge_gains_life_when_it_hits() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_SKIRGE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = resolve_top(&cast(&s, P0, &VAULT_SKIRGE, vec![], life_payment(1)));
    assert_eq!(c.player(P0).life, 18);
    let skirge = c.find_on_battlefield(P0, &VAULT_SKIRGE).unwrap();
    assert!(c.has_keyword(skirge, Keyword::Flying));
    assert!(c.has_keyword(skirge, Keyword::Lifelink));
    assert!(
        c.characteristics(skirge)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    let s = Scenario::new().battlefield(P0, &[VAULT_SKIRGE]).build();
    let skirge = s.find_on_battlefield(P0, &VAULT_SKIRGE).unwrap();
    let hit = hit_unblocked(&s, skirge);
    assert_eq!(hit.player(P1).life, 19);
    assert_eq!(hit.player(P0).life, 21);
}

/// Whispering Specter: "Flying, infect. Whenever this creature deals combat
/// damage to a player, you may sacrifice it. If you do, that player discards a
/// card for each poison counter they have." Counted on resolution, after the
/// poison from this damage.
#[test]
fn whispering_specter_discards_for_each_poison_counter() {
    let build = || {
        let mut s = Scenario::new()
            .battlefield(P0, &[WHISPERING_SPECTER])
            .hand(P1, &[SHOCK, ISLAND, FOREST, SOL_RING, MURDER])
            .build();
        s.player_mut(P1).set_poison(2);
        s
    };
    let s = build();
    let specter = s.find_on_battlefield(P0, &WHISPERING_SPECTER).unwrap();
    assert!(s.has_keyword(specter, Keyword::Flying) && s.has_keyword(specter, Keyword::Infect));
    let c = resolve_top(&hit_unblocked(&s, specter));
    assert_eq!(c.player(P1).poison(), 3);
    let yes = choose(&c, P0, vec![specter]);
    let hand: Vec<ObjectId> = yes.player(P1).hand.iter().copied().take(3).collect();
    let done = settle(&choose(&yes, P1, hand));
    assert!(done.find_on_battlefield(P0, &WHISPERING_SPECTER).is_none());
    assert_eq!(done.player(P1).hand.len(), 2);
    assert_eq!(done.player(P1).graveyard.len(), 3);
    let s = build();
    let specter = s.find_on_battlefield(P0, &WHISPERING_SPECTER).unwrap();
    let c = resolve_top(&hit_unblocked(&s, specter));
    let no = settle(&choose(&c, P0, vec![]));
    assert!(no.find_on_battlefield(P0, &WHISPERING_SPECTER).is_some());
    assert_eq!(no.player(P1).hand.len(), 5);
}
