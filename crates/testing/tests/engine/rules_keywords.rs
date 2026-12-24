//! Keyword abilities (rule 702): double strike, intimidate, fear, landwalk,
//! shroud, protection, lifelink, deathtouch, cycling, typecycling, convoke,
//! delve, persist, undying, wither, infect, exhaust, miracle, boast, riot,
//! devour, storied, power-up, gift, conspire, bargain, job select.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mechanics::gift::Gift;
use mtg_engine::*;

/// Rules 510.4 / 702.4c: a double striker that loses double strike after
/// the first-strike damage step doesn't deal damage again.
#[test]
fn losing_double_strike_between_damage_steps() {
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAGING_REDCAP])
        .hand(P1, &[EATEN_BY_PIRANHAS])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let redcap = s.find_on_battlefield(P0, &RAGING_REDCAP).unwrap();
    let s = attack(&s, P0, &[redcap], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::FirstStrikeCombatDamage && s.priority == Some(P1)
    });
    assert_eq!(s.player(P1).life, 19);
    // Mana empties between steps; give P1 the Aura's mana again.
    let s = Scenario::new().mana(P1, ManaType::Blue, 2).add_to(&s);
    let s = cast(
        &s,
        P1,
        &EATEN_BY_PIRANHAS,
        vec![Target::Object(redcap)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(!s.has_keyword(redcap, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 19, "no second hit");
}

/// Attacks with P0's `attacker` and tries to block it with P1's `blocker`.
fn block_result(
    attacker: OracleId,
    blocker: OracleId,
    p0_extra: &[OracleId],
    p1_extra: &[OracleId],
) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(&attacker))
        .battlefield(P0, p0_extra)
        .battlefield(P1, std::slice::from_ref(&blocker))
        .battlefield(P1, p1_extra)
        .build();
    let a = s.find_on_battlefield(P0, &attacker).unwrap();
    let b = s.find_on_battlefield(P1, &blocker).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: b,
                attacker: a,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

/// Rule 702.13b: intimidate.
#[test]
fn intimidate() {
    assert!(block_result(BLADETUSK_BOAR, BEAR_CUB, &[], &[]).is_err());
    assert!(
        block_result(BLADETUSK_BOAR, RAGING_REDCAP, &[], &[]).is_ok(),
        "shares red"
    );
    assert!(
        block_result(BLADETUSK_BOAR, BURNISHED_HART, &[], &[]).is_ok(),
        "artifact"
    );
}

/// Rule 702.36b: fear.
#[test]
fn fear() {
    assert!(block_result(SEVERED_LEGION, BEAR_CUB, &[], &[]).is_err());
    assert!(
        block_result(SEVERED_LEGION, BOG_WRAITH, &[], &[]).is_ok(),
        "black"
    );
    assert!(
        block_result(SEVERED_LEGION, BURNISHED_HART, &[], &[]).is_ok(),
        "artifact"
    );
}

/// Rule 702.14c: swampwalk, including a land that's a Swamp only through
/// an effect (Urborg, layer 4).
#[test]
fn landwalk() {
    assert!(block_result(BOG_WRAITH, BEAR_CUB, &[], &[]).is_ok());
    assert!(block_result(BOG_WRAITH, BEAR_CUB, &[], &[SWAMP]).is_err());
    assert!(
        block_result(BOG_WRAITH, BEAR_CUB, &[SWAMP], &[]).is_ok(),
        "the defender's"
    );
    assert!(block_result(BOG_WRAITH, BEAR_CUB, &[URBORG_TOMB_OF_YAWGMOTH], &[FOREST]).is_err());
}

/// Rule 702.18a: shroud stops its controller's spells too.
#[test]
fn shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_DENIAL])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_DENIAL).unwrap();
    let err = try_cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalTarget { .. }), "{err}");
}

/// A 2/2 with "Ward—[cost]", and the opponent (P1, active) holding Giant
/// Growth with {G} to target it.
fn warded(cost: ResolutionCost, written: &str, hand: &[OracleId]) -> (GameState, ObjectId) {
    let def = CardDefinition::creature(
        OracleId::new("test-warded"),
        "Test Warded",
        "{1}",
        &[],
        2,
        2,
    )
    .with_ability(Ability::ward_with(cost, written));
    let mut cards = vec![GIANT_GROWTH];
    cards.extend_from_slice(hand);
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, def)
        .hand(P1, &cards)
        .mana(P1, ManaType::Green, 1)
        .build();
    let warded = s.find_on_battlefield_named(P0, "Test Warded").unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(warded)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    (resolve_top(&s), warded)
}

/// Rules 702.21a / 101.1: "Ward abilities of creatures your opponents
/// control don't trigger": the opponent's ward doesn't trigger; the
/// controller's own warded creature still does.
#[test]
fn a_static_ability_may_stop_ward_abilities_from_triggering() {
    let warded = |name: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{1}",
            &[],
            2,
            2,
        )
        .with_ability(Ability::ward("{2}", 0))
    };
    let hunter = CardDefinition::enchantment(OracleId::new("test-hunter"), "Test Hunter", "{B}")
        .with_ability(Ability::Static(StaticAbility::WardDoesntTrigger {
            filter: ObjectFilter::creature().opponent_controls(),
        }));
    let s = Scenario::new()
        .permanent(P0, hunter)
        .permanent(P1, warded("Their Warded"))
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let theirs = s.find_on_battlefield_named(P1, "Their Warded").unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no ward trigger");
    // The Hunter's controller's own warded creature keeps its ward.
    let hunter = CardDefinition::enchantment(OracleId::new("test-hunter"), "Test Hunter", "{B}")
        .with_ability(Ability::Static(StaticAbility::WardDoesntTrigger {
            filter: ObjectFilter::creature().opponent_controls(),
        }));
    let s = Scenario::new()
        .permanent(P0, hunter)
        .permanent(P0, warded("Mine"))
        .active_player(P1)
        .hand(P1, &[GIANT_GROWTH])
        .mana(P1, ManaType::Green, 1)
        .build();
    let mine = s.find_on_battlefield_named(P0, "Mine").unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "its ward triggers");
}

/// Rules 702.21a / 122.1f: "Ward—Get five poison counters": the caster
/// chooses to get them (the spell survives) or not (it's countered).
#[test]
fn ward_may_ask_for_poison_counters() {
    let (s, _) = warded(
        ResolutionCost::Poison { count: 5 },
        "Get five poison counters.",
        &[],
    );
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChooseCost { .. },
            ..
        })
    ));
    let paid = option(&s, P1, 0);
    assert_eq!(paid.player(P1).poison(), 5);
    assert_eq!(paid.stack.len(), 1, "paid: Giant Growth stays");
    let declined = option(&s, P1, 1);
    assert_eq!(declined.player(P1).poison(), 0);
    assert!(declined.stack.is_empty(), "countered");
}

/// Rules 702.21a / 701.9b: "Ward—Discard a card at random": nobody chooses
/// the card; with an empty hand it can't be paid (118.3).
#[test]
fn ward_may_ask_for_a_random_discard() {
    let written = "Discard a card at random.";
    let (s, _) = warded(
        ResolutionCost::DiscardAtRandom { count: 1 },
        written,
        &[FOREST, FOREST],
    );
    let paid = option(&s, P1, 0);
    assert_eq!(paid.player(P1).hand.len(), 1);
    assert_eq!(paid.player(P1).graveyard.len(), 1);
    assert_eq!(paid.stack.len(), 1);
    // No card in hand: countered at once.
    let (s, _) = warded(ResolutionCost::DiscardAtRandom { count: 1 }, written, &[]);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

/// Rules 702.21a / 118.12a: "Ward—Discard a card or pay {2}": the caster
/// chooses which to pay; the discard then asks for the card, the mana for
/// the payment.
#[test]
fn ward_may_offer_a_choice_of_costs() {
    let cost = ResolutionCost::OneOf(vec![
        ResolutionCost::Discard { count: 1 },
        ResolutionCost::Mana {
            mana: ManaCost::parse("{2}").unwrap(),
            life: 0,
        },
    ]);
    let (s, _) = warded(cost, "Discard a card or pay {2}.", &[FOREST, SWAMP]);
    let discarding = option(&s, P1, 0);
    assert!(matches!(
        discarding.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        })
    ));
    let swamp = discarding.find_in_hand(P1, &SWAMP).unwrap();
    let discarded = choose(&discarding, P1, vec![swamp]);
    assert!(discarded.find_in_graveyard(P1, &SWAMP).is_some());
    assert_eq!(discarded.stack.len(), 1, "paid by discarding");
    // Paying {2} without the mana: nothing pays it, so it's declined.
    let paying = option(&s, P1, 1);
    assert!(matches!(
        paying.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    assert!(pay(&paying, P1, None).stack.is_empty());
    // Neither: countered.
    assert!(option(&s, P1, 2).stack.is_empty());
}

/// Rules 702.16c-d: an Aura or Equipment with a quality a permanent has
/// protection from doesn't stay attached to it (704.5m-n).
#[test]
fn protection_drops_auras_and_equipment() {
    let s = Scenario::new()
        .battlefield(P1, &[PROGENITUS])
        .attached(P0, &ANGELIC_DESTINY, P1, &PROGENITUS)
        .attached(P1, &SWIFTFOOT_BOOTS, P1, &PROGENITUS)
        .build();
    let boots = s.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.find_in_graveyard(P0, &ANGELIC_DESTINY).is_some());
    let boots = s.object(boots).unwrap();
    assert!(boots.is_on_battlefield() && boots.attached_to.is_none());
}

/// Rules 701.3b / 702.16c-d: an effect that would attach an Aura or
/// Equipment to a creature with protection from it leaves it where it is.
#[test]
fn an_effect_doesnt_move_an_attachment_onto_what_is_protected_from_it() {
    let onto_knight = || {
        Ability::activated(
            vec![],
            vec![],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Matching(
                    ObjectFilter::creature().with(Predicate::Subtype(vec!["Knight".into()])),
                ),
            },
        )
        .with_text("{0}: Attach this to the Knight.")
    };
    let aura = CardDefinition::aura(
        OracleId::new("test-halo"),
        "Test Halo",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(onto_knight());
    let equipment =
        CardDefinition::equipment(OracleId::new("test-lance"), "Test Lance", "{W}", "{0}")
            .with_ability(onto_knight());
    let knight = |protected: bool| {
        let knight = CardDefinition::creature(
            OracleId::new("test-knight"),
            "Test Knight",
            "{B}",
            &["Knight"],
            2,
            2,
        );
        if protected {
            knight.with_ability(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(mana::Color::White),
            ))
        } else {
            knight
        }
    };
    for attachment in [aura, equipment] {
        for protected in [true, false] {
            let mut s = Scenario::new()
                .battlefield(P0, &[BEAR_CUB])
                .permanent(P0, attachment.clone())
                .permanent(P0, knight(protected))
                .build();
            let it = s.find_on_battlefield_named(P0, &attachment.name).unwrap();
            let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
            let to = s.find_on_battlefield_named(P0, "Test Knight").unwrap();
            s.object_mut(it).unwrap().attached_to = Some(bear);
            let i = ability_index(&s, it, "Attach this");
            let s = activate(&s, P0, it, i, vec![], Payment::default()).unwrap();
            let s = resolve_top(&s);
            assert_eq!(
                s.object(it).and_then(|o| o.attached_to),
                Some(if protected { bear } else { to }),
                "{}",
                attachment.name
            );
        }
    }
}

/// Rules 702.15c / 702.2e: a source that has left the battlefield as its
/// "when this dies" ability deals damage uses its last known information:
/// it had lifelink and deathtouch.
#[test]
fn lifelink_and_deathtouch_use_last_known_information() {
    let martyr = CardDefinition::creature(
        OracleId::new("test-martyr"),
        "Test Martyr",
        "{B}",
        &[],
        1,
        1,
    )
    .with_keywords(&[Keyword::Lifelink, Keyword::Deathtouch])
    .with_ability(Ability::triggered(
        Trigger::this_dies(),
        vec![TargetSpec::creature()],
        Effect::damage(1, 0),
    ));
    let s = Scenario::new()
        .permanent(P0, martyr)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .life(P0, 10)
        .build();
    let martyr = s.find_on_battlefield_named(P0, "Test Martyr").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(martyr)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 11, "lifelink");
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "deathtouch");
}

/// Rule 702.29a: cycling works from the hand: pay, discard it, draw.
#[test]
fn cycling() {
    let s = Scenario::new()
        .hand(P0, &[LONELY_SANDBAR])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sandbar = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let s = activate(&s, P0, sandbar, 2, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_in_graveyard(P0, &LONELY_SANDBAR).is_some(),
        "discarded as a cost"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rule 702.29e: swampcycling searches for a Swamp card; 702.29a: it can't
/// be activated from the battlefield.
#[test]
fn typecycling() {
    let s = Scenario::new()
        .hand(P0, &[TWISTED_ABOMINATION])
        .battlefield(P0, &[TWISTED_ABOMINATION])
        .library(P0, &[FOREST, SWAMP, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let on_bf = s.find_on_battlefield(P0, &TWISTED_ABOMINATION).unwrap();
    let err = activate(&s, P0, on_bf, 1, vec![], Payment::from_pool()).unwrap_err();
    assert!(matches!(err, InvalidAction::WrongZone { .. }), "{err}");
    let card = s.find_in_hand(P0, &TWISTED_ABOMINATION).unwrap();
    let s = resolve_top(&activate(&s, P0, card, 1, vec![], Payment::from_pool()).unwrap());
    let swamp = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Swamp")
        .unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Rule 702.29e: "artifact landcycling" finds a card that's both an artifact
/// and a land.
#[test]
fn typecycling_with_two_card_types_finds_a_card_of_both() {
    let id = OracleId::new("test-companion");
    let cycler = CardDefinition::artifact(id.clone(), "Test Companion", "{7}")
        .with_ability(Ability::typecycling("Artifact land", "{2}"));
    let land =
        CardDefinition::land(OracleId::new("test-seat"), "Test Seat").also_type(CardType::Artifact);
    let s = Scenario::new()
        .card_in_hand(P0, cycler)
        .library(P0, &[FOREST, SOL_RING])
        .card_in_library(P0, land)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cycle(&s, P0, &id));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("a search: {:?}", s.pending);
    };
    let names: Vec<&str> = candidates
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.as_str())
        .collect();
    assert_eq!(names, ["Test Seat"]);
}

/// Rule 702.51a: each creature tapped for convoke pays for {1} or one mana
/// of its color; the rest is paid with mana.
#[test]
fn convoke() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BEAR_CUB, LLANOWAR_ELVES, RAGING_REDCAP, SAVANNAH_LIONS],
        )
        .hand(P0, &[SIEGE_WURM])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ids: Vec<ObjectId> = [BEAR_CUB, LLANOWAR_ELVES, RAGING_REDCAP, SAVANNAH_LIONS]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let pay = |tapped: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Convoke(tapped)],
        ..Payment::from_pool()
    };
    // Two green creatures pay {G}{G}... the red and white ones pay {2}.
    let s2 = cast(&s, P0, &SIEGE_WURM, vec![], pay(ids.clone()));
    assert!(ids.iter().all(|id| s2.object(*id).unwrap().tapped));
    assert_eq!(s2.player(P0).mana_pool.total(), 0);
    let s2 = resolve_top(&s2);
    assert!(s2.find_on_battlefield(P0, &SIEGE_WURM).is_some());
    // Non-green creatures can't pay for {G}{G}: with three of them and one
    // green mana, {G} is missing.
    let err = try_cast(&s, P0, &SIEGE_WURM, vec![], pay(ids[2..].to_vec())).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

/// Rule 702.66a: each card exiled for delve pays for {1}.
#[test]
fn delve() {
    let s = Scenario::new()
        .hand(P0, &[TREASURE_CRUISE])
        .graveyard(P0, &[FOREST; 7])
        .library(P0, &[SWAMP; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let s = cast(
        &s,
        P0,
        &TREASURE_CRUISE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Delve(yard)],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.player(P0).graveyard.len(), 0);
    assert_eq!(s.exile.len(), 7);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Rules 702.79 / 702.79a / 702.93 / 702.93a: persist and undying return the creature once,
/// with a counter; the counter stops the next return.
#[test]
fn persist_and_undying() {
    let s = Scenario::new()
        .battlefield(P0, &[KITCHEN_FINKS, YOUNG_WOLF])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .active_player(P1)
        .build();
    let bolt = |s: &GameState, card: &OracleId| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        let s = cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        );
        // The spell, then the dies trigger, then (Finks) its enters trigger.
        let mut s = s;
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    let s = bolt(&s, &KITCHEN_FINKS);
    let finks = s
        .find_on_battlefield(P0, &KITCHEN_FINKS)
        .expect("persisted");
    assert_eq!(
        s.object(finks)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!((s.power(finks), s.toughness(finks)), (Some(2), Some(1)));
    assert_eq!(s.player(P0).life, 22, "entered twice");
    let s = bolt(&s, &KITCHEN_FINKS);
    assert!(
        s.find_in_graveyard(P0, &KITCHEN_FINKS).is_some(),
        "had a -1/-1 counter"
    );
    let s = bolt(&s, &YOUNG_WOLF);
    let wolf = s.find_on_battlefield(P0, &YOUNG_WOLF).expect("undying");
    assert_eq!((s.power(wolf), s.toughness(wolf)), (Some(2), Some(2)));
}

/// Rules 120.3b / 120.3d: infect deals damage to players as poison and to
/// creatures (like wither) as -1/-1 counters.
#[test]
fn wither_and_infect() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GLISTENER_ELF, SICKLE_RIPPER])
        .battlefield(P1, &[SIEGE_WURM])
        .build();
    let elf = s.find_on_battlefield(P0, &GLISTENER_ELF).unwrap();
    let ripper = s.find_on_battlefield(P0, &SICKLE_RIPPER).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = attack(&s, P0, &[elf, ripper], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, wurm, ripper);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).poison(), 1);
    assert_eq!(s.player(P1).life, 20);
    let wurm_obj = s.object(wurm).expect("survives");
    assert_eq!(wurm_obj.counter(&CounterKind::MinusOneMinusOne), 2);
    assert_eq!(wurm_obj.damage, 0, "no damage marked");
    assert_eq!(s.power(wurm), Some(3));
}

/// Rules 702.80a / 120.3d: "all damage is dealt as though its source had
/// wither" (Everlasting Torment): a spell's damage to a creature becomes
/// -1/-1 counters; damage to a player is still life loss; the source
/// doesn't gain wither.
#[test]
fn rule_702_80a_damage_dealt_as_though_its_source_had_wither() {
    let s = Scenario::new()
        .battlefield(P0, &[EVERLASTING_TORMENT])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    let wurm_obj = s.object(wurm).expect("survives");
    assert_eq!(wurm_obj.counter(&CounterKind::MinusOneMinusOne), 3);
    assert_eq!(wurm_obj.damage, 0, "no damage marked");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Rule 702.29c: "when you cycle this card" triggers as the card is
/// discarded to pay its cycling cost, from the graveyard it went to, and
/// resolves before the cycling ability's draw.
#[test]
fn cycling_trigger_death_pulse() {
    let s = Scenario::new()
        .hand(P0, &[DEATH_PULSE])
        .library(P0, &[FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let pulse = s.find_in_hand(P0, &DEATH_PULSE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = activate(&s, P0, pulse, 1, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(s.stack.len(), 2, "the cycling ability and its trigger");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.power(bear), Some(1), "-1/-1 until end of turn");
    assert!(s.find_in_hand(P0, &FOREST).is_none(), "the draw is below");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &DEATH_PULSE).is_some());
}

fn embalmer(embalm: Option<&str>) -> CardDefinition {
    let card = CardDefinition::creature(
        OracleId::new("test-embalmer"),
        "Embalmer",
        "{2}{G}",
        &["Snake"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Reach]);
    match embalm {
        Some(cost) => card.with_ability(Ability::embalm(cost)),
        None => card,
    }
}

/// Rule 702.128a: "Embalm [cost]": from the graveyard, as a sorcery, pay
/// and exile the card to create a token copy of it that's white, has no
/// mana cost and is a Zombie in addition to its other types (707.9b).
#[test]
fn embalm_makes_a_white_zombie_token_copy() {
    let s = Scenario::new()
        .card_in_graveyard(P0, embalmer(Some("{1}{W}")))
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_graveyard_named(P0, "Embalmer").unwrap();
    let i = ability_index(&s, card, "Embalm");
    let after = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.exile.is_empty() && after.exile.len() == 1,
        "exiled as a cost"
    );
    let s = resolve_top(&after);
    let token = s.find_on_battlefield_named(P0, "Embalmer").unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token);
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!(c.mana_cost, None);
    assert_eq!(c.mana_value(), 0);
    assert!(c.has_subtype("Zombie") && c.has_subtype("Snake"));
    assert!(s.has_keyword(token, Keyword::Reach));
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(2)));
}

/// "You may have this creature enter as a copy of any creature on the
/// battlefield, except if this creature was embalmed, the token has no
/// mana cost, it's white, and it's a Zombie in addition", with embalm.
fn embalmed_shifter() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-embalmed-shifter"),
        "Embalmed Shifter",
        "{2}{U}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions::default().except_if(
            CopyCountersIf::Embalmed,
            CopyExceptions {
                no_mana_cost: true,
                set_colors: Some(vec![Color::White]),
                add_subtypes: vec!["Zombie".to_string()],
                ..Default::default()
            },
        ),
        then: None,
    }))
    .with_ability(Ability::embalm("{0}"))
}

/// Rules 702.128b / 707.9b: a token created by a resolving embalm ability
/// is "embalmed": the copy exception that applies only then does; the
/// card cast from hand copies without it.
#[test]
fn rule_702_128b_an_embalmed_token_enters_as_a_copy_with_the_exceptions() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_graveyard(P0, embalmed_shifter())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_graveyard_named(P0, "Embalmed Shifter").unwrap();
    let i = ability_index(&s, card, "Embalm");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![bears]);
    let token = *s.battlefield.last().unwrap();
    assert!(s.object(token).unwrap().embalmed);
    let c = s.characteristics(token).unwrap();
    assert_eq!(c.name, "Grizzly Bears");
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!(c.mana_cost, None);
    assert!(c.has_subtype("Zombie") && c.has_subtype("Bear"));

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, embalmed_shifter())
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let shifter = s.find_in_hand_named(P0, "Embalmed Shifter").unwrap();
    let s = resolve_top(&cast_from(&s, P0, shifter, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![bears]);
    let copy = *s.battlefield.last().unwrap();
    assert!(!s.object(copy).unwrap().embalmed);
    let c = s.characteristics(copy).unwrap();
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(c.mana_cost.is_some());
    assert!(!c.has_subtype("Zombie"));
}

/// Rule 702.128a: "Activate only as a sorcery", from the graveyard only.
#[test]
fn embalm_only_from_the_graveyard_as_a_sorcery() {
    let s = Scenario::new()
        .permanent(P0, embalmer(Some("{0}")))
        .card_in_graveyard(P0, embalmer(Some("{0}")))
        .build();
    let on_battlefield = s.find_on_battlefield_named(P0, "Embalmer").unwrap();
    let in_graveyard = s.find_in_graveyard_named(P0, "Embalmer").unwrap();
    let i = ability_index(&s, in_graveyard, "Embalm");
    assert!(activate(&s, P0, on_battlefield, i, vec![], Payment::default()).is_err());
    // On the opponent's turn: not as a sorcery.
    let theirs = act(
        &Scenario::new()
            .card_in_graveyard(P0, embalmer(Some("{0}")))
            .active_player(P1)
            .build(),
        GameAction::pass(P1),
    );
    let card = theirs.find_in_graveyard_named(P0, "Embalmer").unwrap();
    assert!(activate(&theirs, P0, card, i, vec![], Payment::default()).is_err());
    assert!(activate(&s, P0, in_graveyard, i, vec![], Payment::default()).is_ok());
}

/// Rules 702.128a / 613.1f / 118.6: embalm granted until end of turn with
/// "the embalm cost is equal to its mana cost".
#[test]
fn granted_embalm_costs_the_cards_mana_cost() {
    let wrapper = CardDefinition::artifact(OracleId::new("test-wrapper"), "Wrapper", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature),
            )],
            Effect::gain_ability(Objects::Target(0), Ability::embalm_equal_to_mana_cost()),
        ));
    let granted = |colorless: u32| {
        let s = Scenario::new()
            .permanent(P0, wrapper.clone())
            .card_in_graveyard(P0, embalmer(None))
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, colorless)
            .build();
        let wrapper = s.find_on_battlefield_named(P0, "Wrapper").unwrap();
        let card = s.find_in_graveyard_named(P0, "Embalmer").unwrap();
        let s = resolve_top(
            &activate(
                &s,
                P0,
                wrapper,
                0,
                vec![Target::Object(card)],
                Payment::default(),
            )
            .unwrap(),
        );
        (s, card)
    };
    // {2}{G}: two mana isn't enough.
    let (s, card) = granted(1);
    let i = ability_index(&s, card, "Embalm");
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err());
    let (s, card) = granted(2);
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert!(s.find_on_battlefield_named(P0, "Embalmer").is_some());
}

/// Rules 702.29c / 107.3e: a "when you cycle this card" ability that refers
/// to X uses the X paid for the cycling cost ("Cycling {X}{1}"), in its
/// target's mana value too.
#[test]
fn a_cycle_trigger_uses_the_x_of_its_cycling_cost() {
    let cycler =
        CardDefinition::creature(OracleId::new("test-x-cycler"), "X Cycler", "{3}", &[], 1, 1)
            .with_ability(Ability::cycling("{X}{1}"))
            .with_ability(Ability::triggered(
                Trigger::CycleThis,
                vec![
                    TargetSpec::object(ObjectFilter::creature().mana_value_amount(Amount::X))
                        .optional(),
                ],
                Effect::seq(vec![
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::X,
                    },
                    Effect::Destroy(Objects::Target(0)),
                ]),
            ));
    let s = Scenario::new()
        .card_in_hand(P0, cycler)
        .library(P0, &[FOREST])
        .battlefield(P1, &[BEAR_CUB, CRAW_WURM])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_hand_named(P0, "X Cycler").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = activate_x(&s, P0, card, 0, vec![], Payment::from_pool(), 2).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    // The Craw Wurm (mana value 6) isn't X = 2.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(wurm)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Rule 702.177a: "Exhaust — [Cost]: [Effect]" means "[Cost]: [Effect].
/// Activate only once." Liliana, the Repentant's exhaust ability can't be
/// activated a second time, that turn or any later one.
#[test]
fn an_exhaust_ability_can_be_activated_only_once() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_REPENTANT])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .mana(P0, ManaType::Black, 12)
        .build();
    let liliana = s.find_on_battlefield(P0, &LILIANA_THE_REPENTANT).unwrap();
    let bears = s.player(P0).graveyard.clone();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            liliana,
            1,
            vec![Target::Object(bears[0])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // Liliana's mill trigger for the Bear entering.
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    let again = |s: &GameState| {
        activate(
            s,
            P0,
            liliana,
            1,
            vec![Target::Object(bears[1])],
            Payment::from_pool(),
        )
    };
    assert!(again(&s).is_err(), "already activated this turn");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = Scenario::new().mana(P0, ManaType::Black, 6).add_to(&s);
    assert!(again(&s).is_err(), "nor on a later turn");
}

/// Rules 702.191 / 702.191a: increment puts a +1/+1 counter on the creature when the
/// mana spent to cast a spell is greater than its power or its toughness;
/// a spell cast without paying mana (rule 601.2h: nothing spent) doesn't.
#[test]
fn increment_compares_the_mana_spent_with_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[HUNGRY_GRAFFALON])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let giraffe = s.find_on_battlefield(P0, &HUNGRY_GRAFFALON).unwrap();
    let counters = |s: &GameState| {
        s.object(giraffe)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };

    // Three mana isn't more than 3/4.
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger");
    let s = resolve_top(&s);
    assert_eq!(counters(&s), 0);

    // Five mana is more than its power.
    let s = cast(&s, P0, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "increment triggers");
    let s = resolve_top(&s);
    assert_eq!(counters(&s), 1);
    // Now 4/5: the condition is checked again as it resolves (603.4), so
    // the counter it got is the one it asked for.
    assert_eq!(s.power(giraffe), Some(4));
}

/// Rules 702.192 / 702.192a: a paradigm spell is exiled as it resolves; the first time
/// a spell with its name resolves for its controller, at the beginning of
/// each of their precombat main phases a copy of it is created in exile,
/// which they may cast without paying its mana cost. A later spell with the
/// same name doesn't set up another.
#[test]
fn paradigm_exiles_the_spell_and_offers_a_free_copy_each_first_main_phase() {
    let s = Scenario::new()
        .hand(P0, &[DECORUM_DISSERTATION])
        .library(P0, &[FOREST; 12])
        .library(P1, &[FOREST; 12])
        .mana(P0, ManaType::Black, 5)
        .build();
    let hand = s.player(P0).hand.len();
    let s = cast(
        &s,
        P0,
        &DECORUM_DISSERTATION,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 2);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_in_graveyard(P0, &DECORUM_DISSERTATION).is_none());
    let exiled = exiled(&s, &DECORUM_DISSERTATION);

    // P0's next precombat main phase: the delayed ability offers the copy.
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastCopy { .. },
                ..
            })
        )
    });
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        _ => unreachable!(),
    };
    let life = s.player(P0).life;
    let s = cast_from(
        &s,
        P0,
        copy,
        vec![Target::Player(P0)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life - 2, "the copy resolved");
    assert!(
        s.object(exiled).is_some_and(|o| o.zone == Zone::Exile),
        "the card stays in exile"
    );
    assert_eq!(
        s.delayed_triggers.len(),
        1,
        "the copy's resolution isn't the first: no second delayed ability"
    );
}

fn free_payment() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    }
}

/// Rule 702.85a: cascade exiles cards from the top until a nonland card
/// with lesser mana value, which may be cast without paying its mana cost;
/// the rest go on the bottom in a random order. Quandrix gives instants and
/// sorceries cast from hand cascade (rule 610.5), not the card cast by
/// cascade from exile.
#[test]
fn cascade_casts_a_cheaper_card_and_bottoms_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[QUANDRIX_THE_PROOF])
        .library(P0, &[FOREST, FOREST, QUICK_STUDY, SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &QUANDRIX_THE_PROOF, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "cascade triggers");
    let s = resolve_top(&s);
    let hit = match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::CastIfAble {
                    card,
                    free: true,
                    optional: true,
                    cost: None,
                    ..
                },
            ..
        }) => *card,
        other => panic!("expected the cascade cast, got {other:?}"),
    };
    assert_eq!(s.object(hit).unwrap().card.name, "Quick Study");
    assert_eq!(s.exile.len(), 3, "two Forests and the hit");
    let s = cast_from(&s, P0, hit, vec![], free_payment()).unwrap();
    assert_eq!(
        s.stack.len(),
        2,
        "Quick Study (no cascade: cast from exile) over Quandrix"
    );
    assert!(s.exile.is_empty(), "the rest went to the bottom");
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library[0], "Savannah Lions");
    assert_eq!(library.len(), 4);

    // An instant cast from hand while Quandrix is out cascades too.
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &QUANDRIX_THE_PROOF).is_some());
    let s = Scenario::new()
        .hand(P0, &[QUICK_STUDY])
        .mana(P0, ManaType::Blue, 3)
        .add_to(&s);
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "cascade from Quandrix's grant");
}

/// Rule 702.85b: an action allowed "as you cascade" is taken after the
/// exiling and before the cast: a test permanent that says "As you cascade,
/// you may put a land card from among the exiled cards onto the battlefield
/// tapped"; the cascade then still casts its hit and bottoms the rest.
#[test]
fn as_you_cascade_actions_come_between_the_exiling_and_the_cast() {
    let herald = CardDefinition::creature(
        OracleId::new("test-cascade-herald"),
        "Test Cascade Herald",
        "{G}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::AsYouCascade(Box::new(
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_exile()
                        .with_type(CardType::Land)
                        .among(Objects::named("exiled")),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            ])),
        },
    ))));
    let base = Scenario::new()
        .permanent(P0, herald)
        .hand(P0, &[QUANDRIX_THE_PROOF])
        .library(P0, &[FOREST, FOREST, QUICK_STUDY, SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&base, P0, &QUANDRIX_THE_PROOF, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 3, "exiled before the action");
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    let declined = option(&s, P0, 0);
    let s = option(&s, P0, 1);
    let forest = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(lands.len(), 1);
    assert!(s.object(lands[0]).unwrap().tapped);
    // Then the cascade goes on: the hit may be cast; the rest go to the bottom.
    for s in [s, declined] {
        let hit = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) => *card,
            other => panic!("expected the cascade cast, got {other:?}"),
        };
        assert_eq!(s.object(hit).unwrap().card.name, "Quick Study");
        let s = cast_from(&s, P0, hit, vec![], free_payment()).unwrap();
        assert!(s.exile.is_empty());
        let bottomed = s.find_all_on_battlefield(P0, &FOREST).len();
        assert_eq!(s.player(P0).library.len(), 4 - bottomed);
    }
}

/// Rule 702.40a: storm copies the spell for each spell cast before it this
/// turn, by any player.
#[test]
fn storm_copies_for_each_spell_cast_before() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMARI_THE_INSPIRATION])
        .hand(P0, &[QUICK_STUDY, QUICK_STUDY, QUICK_STUDY])
        .library(P0, &[FOREST; 20])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "storm triggers");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "no spell before it: no copy");
    let s = resolve_top(&s);
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    // The third one's storm: two copies.
    let s = resolve_top(&s);
    assert_eq!(
        s.stack.len(),
        1 + 1 + 1 + 2,
        "two spells, one storm trigger left, two copies"
    );
}

/// Rule 608.2g: "cast any number of spells from among them": one at a time,
/// in the order the player chooses, until they stop.
#[test]
fn cast_any_number_offers_the_rest_after_each_cast() {
    let s = Scenario::new()
        .hand(P0, &[IMPROVISATION_CAPSTONE])
        .library(
            P0,
            &[FOREST, QUICK_STUDY, WILD_HYPOTHESIS, SAVANNAH_LIONS, FOREST],
        )
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = cast(
        &s,
        P0,
        &IMPROVISATION_CAPSTONE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Forest (0), Quick Study (3), Wild Hypothesis (1): total 4.
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => cards.clone(),
        other => panic!("expected cast-any-of, got {other:?}"),
    };
    assert_eq!(cards.len(), 2, "the Forest can't be cast");
    let study = *cards
        .iter()
        .find(|c| s.object(**c).unwrap().card.name == "Quick Study")
        .unwrap();
    let s = cast_from(&s, P0, study, vec![], free_payment()).unwrap();
    let rest = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected the rest offered, got {other:?}"),
    };
    assert_eq!(rest.len(), 1);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(
        s.find_in_graveyard(P0, &IMPROVISATION_CAPSTONE).is_none(),
        "paradigm exiles it"
    );
    assert_eq!(s.stack.len(), 1, "Quick Study");
    assert_eq!(
        s.player(P0).library.len(),
        2,
        "Savannah Lions and a Forest stay"
    );
}

/// Rules 702.153 / 702.153b: with two instances of casualty (its own casualty 2 and
/// Silverquill's casualty 1), each is paid with a creature of its own and
/// copies the spell on its own; no more creatures than instances.
#[test]
fn several_casualty_instances_are_paid_separately() {
    let spell =
        CardDefinition::instant(OracleId::new("test-casualty-2"), "Test Casualty Two", "{0}")
            .with_ability(Ability::casualty(2))
            .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SILVERQUILL_THE_DISPUTANT,
                SAVANNAH_LIONS,
                BEAR_CUB,
                SERRA_ANGEL,
            ],
        )
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Casualty Two").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let with = |sacrificed: &[ObjectId]| Payment {
        additional: sacrificed
            .iter()
            .map(|c| AdditionalCost::Casualty(*c))
            .collect(),
        ..Payment::default()
    };
    let s2 = cast_from(&s, P0, card, vec![], with(&[lions, cub])).unwrap();
    assert_eq!(s2.stack.len(), 3, "the spell and two casualty triggers");
    assert!(s2.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s2.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s1 = cast_from(&s, P0, card, vec![], with(&[lions])).unwrap();
    assert_eq!(s1.stack.len(), 2, "one instance paid");
    assert!(
        cast_from(&s, P0, card, vec![], with(&[lions, cub, angel])).is_err(),
        "only two instances"
    );
}

/// Rule 702.153a: casualty: sacrificing a creature with enough power as an
/// optional additional cost copies the spell as it's cast; a creature with
/// too little power can't pay it, and a spell without casualty can't.
#[test]
fn casualty_sacrifices_and_copies() {
    let weak = CardDefinition::creature(OracleId::new("weak"), "Weakling", "{0}", &["Human"], 0, 1);
    let s = Scenario::new()
        .battlefield(P0, &[SILVERQUILL_THE_DISPUTANT, SAVANNAH_LIONS])
        .permanent(P0, weak)
        .hand(P0, &[QUICK_STUDY, BEAR_CUB])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let weakling = s.find_on_battlefield_named(P0, "Weakling").unwrap();
    let paying = |id| Payment {
        additional: vec![AdditionalCost::Casualty(id)],
        ..Payment::default()
    };
    assert!(
        try_cast(&s, P0, &QUICK_STUDY, vec![], paying(weakling)).is_err(),
        "power 0"
    );
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], paying(lions)).is_err(),
        "a creature spell has no casualty"
    );
    let s = cast(&s, P0, &QUICK_STUDY, vec![], paying(lions));
    assert!(
        s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some(),
        "sacrificed"
    );
    assert_eq!(s.stack.len(), 2, "the casualty trigger");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the copy over the spell");
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), hand + 4);
}

/// Rules 702.153a / 107.3a / 707.9b / 306.5b: casualty X: X is chosen as
/// the spell is cast (the action's X), and the creature sacrificed has
/// power X or greater; the copy "isn't legendary and has starting loyalty
/// X".
#[test]
fn casualty_x_copies_with_starting_loyalty_x() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-casualty-walker"),
        "Test Casualty Walker",
        "{0}",
        "Nixilis",
        3,
    )
    .legendary()
    .with_ability(Ability::casualty_x(
        CopyExceptions {
            not_legendary: true,
            ..Default::default()
        },
        true,
    ));
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .card_in_hand(P0, walker)
        .build();
    let card = s.find_in_hand_named(P0, "Test Casualty Walker").unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let paying = |id| Payment {
        additional: vec![AdditionalCost::Casualty(id)],
        ..Payment::default()
    };
    let cast_x = |x: u32, id| {
        apply(
            &s,
            GameAction::cast(P0, card).payment(paying(id)).x(x).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_x(5, angel).is_err(), "Serra Angel has power 4");
    let s2 = cast_x(4, angel).unwrap();
    assert!(s2.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s2.stack.len(), 2, "the casualty trigger");
    let s2 = resolve_top(&s2);
    let s2 = resolve_top(&s2);
    let copy = s2
        .find_on_battlefield_named(P0, "Test Casualty Walker")
        .unwrap();
    let chars = s2.characteristics(copy).unwrap();
    assert!(!chars.is_legendary(), "the copy isn't legendary");
    assert_eq!(s2.object(copy).unwrap().counter(&CounterKind::Loyalty), 4);
    assert!(
        s2.object(copy).unwrap().card.is_token,
        "the copy became a token"
    );
    let s2 = resolve_top(&s2);
    let walkers: Vec<ObjectId> = s2
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s2.object(*id).unwrap().card.name == "Test Casualty Walker")
        .collect();
    assert_eq!(walkers.len(), 2, "both stay: only one is legendary");
    let original = walkers.iter().find(|id| **id != copy).unwrap();
    assert_eq!(
        s2.object(*original).unwrap().counter(&CounterKind::Loyalty),
        3
    );
    // A smaller X than the power is allowed.
    let s1 = resolve_top(&resolve_top(&cast_x(1, angel).unwrap()));
    let copy = s1
        .find_on_battlefield_named(P0, "Test Casualty Walker")
        .unwrap();
    assert_eq!(s1.object(copy).unwrap().counter(&CounterKind::Loyalty), 1);
    // Without a casualty paid, no X.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card).x(2).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "X is only for the casualty cost"
    );
    // The client is told X goes with casualty.
    let info = mtg_engine::queries::cast_info(&s, card, false).unwrap();
    assert!(info.casualty_x);
    assert!(info.has_x);
    assert!(info.labels.x.as_deref().unwrap().contains("casualty X"));
}

/// Rules 702.142 / 702.142a: a boast ability can be activated only if its creature
/// attacked this turn, and only once each turn.
#[test]
fn boast_only_after_attacking_and_once_each_turn() {
    let boaster = CardDefinition::creature(
        OracleId::new("test-boaster"),
        "Boaster",
        "{R}",
        &["Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::boast(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::draw(1),
        )
        .with_text("Boast — {1}: Draw a card."),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, boaster)
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let boaster = s.find_on_battlefield_named(P0, "Boaster").unwrap();
    assert!(
        activate(&s, P0, boaster, 0, vec![], Payment::from_pool()).is_err(),
        "hasn't attacked"
    );
    let s = attack(&s, P0, &[boaster], P1);
    let s = resolve_top(&activate(&s, P0, boaster, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        activate(&s, P0, boaster, 0, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
}

/// Rule 702.136b: each instance of riot works separately: two riots ask
/// twice, and each counter chosen is one more +1/+1 counter.
#[test]
fn riot_instances_work_separately() {
    let rioter = CardDefinition::creature(
        OracleId::new("test-rioter"),
        "Rioter",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(Ability::riot())
    .with_ability(Ability::riot());
    let s = Scenario::new()
        .card_in_hand(P0, rioter)
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = OracleId::new("test-rioter");
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::from_pool()));
    let rioter = enter_choice_for(&s, &id);
    let s = option(&s, P0, 1);
    enter_choice_for(&s, &id);
    let both = option(&s, P0, 1);
    assert_eq!(both.power(rioter), Some(3));
    let mixed = option(&s, P0, 0);
    assert_eq!(mixed.power(rioter), Some(2));
    assert!(mixed.has_keyword(rioter, Keyword::Haste));
}

/// Rules 702.82 / 702.82a: devour N: any number of creatures sacrificed as it
/// enters, N +1/+1 counters for each; "enters with" counters are put on it
/// (122.6), so "whenever counters are put" sees them.
#[test]
fn devour_sacrifices_creatures_as_it_enters() {
    let devourer = CardDefinition::creature(
        OracleId::new("test-devourer"),
        "Devourer",
        "{B}",
        &["Horror"],
        1,
        1,
    )
    .with_ability(Ability::devour(2));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .card_in_hand(P0, devourer)
        .mana(P0, ManaType::Black, 1)
        .build();
    let id = OracleId::new("test-devourer");
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::from_pool()));
    let Some(Decision::EnterSacrificing {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "creatures only");
    let s = choose(&s, P0, candidates.clone());
    assert_eq!(s.power(object), Some(5));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

/// Rules 702.82a / 614.12: a creature with devour can't devour a creature
/// entering at the same time (rulings): put onto the battlefield together
/// from the graveyard, the Devourer may sacrifice only the creature
/// already there.
#[test]
fn rule_702_82a_devour_cant_sacrifice_a_creature_entering_with_it() {
    let devourer = CardDefinition::creature(
        OracleId::new("test-devourer"),
        "Devourer",
        "{B}",
        &["Horror"],
        1,
        1,
    )
    .with_ability(Ability::devour(2));
    let reanimate =
        CardDefinition::sorcery(OracleId::new("test-mass-return"), "Mass Return", "{0}").spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )),
        );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_graveyard(P0, devourer)
        .graveyard(P0, &[SAVANNAH_LIONS])
        .card_in_hand(P0, reanimate)
        .build();
    let card = s.find_in_hand_named(P0, "Mass Return").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(candidates, vec![bear], "not the Lions entering with it");
}

/// Rules 702.82a / 614.12b: two creatures with devour entering at the same
/// time each choose what to devour, the second knowing the first's choice
/// (it can't devour the same creature), and "all creatures devoured this
/// way are sacrificed at the same time" (rulings): "whenever one or more
/// creatures die" triggers once.
#[test]
fn rule_702_82a_devourers_entering_together_sacrifice_at_once() {
    let devourer = |name: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{B}",
            &["Horror"],
            1,
            1,
        )
        .with_ability(Ability::devour(1))
    };
    let mourner = CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever one or more creatures die, you gain 1 life."),
        );
    let reanimate =
        CardDefinition::sorcery(OracleId::new("test-mass-return"), "Mass Return", "{0}").spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )),
        );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .permanent(P0, mourner)
        .card_in_graveyard(P0, devourer("Gulper"))
        .card_in_graveyard(P0, devourer("Gobbler"))
        .card_in_hand(P0, reanimate)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Mass Return").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let Some(Decision::EnterSacrificing {
        object: first,
        candidates,
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the first devour choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, vec![bear]);
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "not sacrificed before the other choice"
    );
    let Some(Decision::EnterSacrificing {
        object: second,
        candidates,
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the second devour choice, got {:?}", s.pending);
    };
    assert_ne!(first, second);
    assert_eq!(candidates, vec![lions], "not the Bear Cub already chosen");
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.power(first), Some(2));
    assert_eq!(s.power(second), Some(2));
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 21, "one event: triggers once");
}

/// A {B} 1/1 with devour 1 and "When this creature enters, you gain 1
/// life for each Cat it devoured."
fn cat_devourer() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-cat-eater"),
        "Cat Eater",
        "{B}",
        &["Horror"],
        1,
        1,
    )
    .with_ability(Ability::devour(1))
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Devoured(ObjectFilter::creature().subtype("Cat")),
            },
        })
        .with_text("When this creature enters, you gain 1 life for each Cat it devoured."),
    )
}

/// Rules 702.82b / 603.10a: "for each Cat it devoured" counts what it
/// sacrificed to devour that was a Cat as it last existed; the Bear Cub
/// isn't one.
#[test]
fn rule_702_82b_what_it_devoured() {
    for (sacrificed, life) in [(0, 20), (1, 21), (2, 21)] {
        let s = Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
            .card_in_hand(P0, cat_devourer())
            .mana(P0, ManaType::Black, 1)
            .build();
        let id = OracleId::new("test-cat-eater");
        let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::from_pool()));
        let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
            panic!("expected devour's choice, got {:?}", s.pending);
        };
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let mut chosen = vec![lions];
        chosen.extend(candidates.iter().copied().filter(|c| *c != lions));
        chosen.truncate(sacrificed);
        let s = resolve_stack(&choose(&s, P0, chosen));
        assert_eq!(s.player(P0).life, life, "devoured {sacrificed}");
    }
}

/// Rule 400.7: a devourer that leaves and comes back is a new object that
/// devoured nothing.
#[test]
fn rule_702_82b_a_new_object_devoured_nothing() {
    let flicker = CardDefinition::instant(OracleId::new("test-flicker"), "Flicker", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .card_in_hand(P0, cat_devourer())
        .card_in_hand(P0, flicker)
        .mana(P0, ManaType::Black, 1)
        .build();
    let id = OracleId::new("test-cat-eater");
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::from_pool()));
    let Some(Decision::EnterSacrificing {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected devour's choice");
    };
    let s = resolve_stack(&choose(&s, P0, candidates));
    assert_eq!(s.object(object).unwrap().devoured.len(), 1);
    let f = s.find_in_hand_named(P0, "Flicker").unwrap();
    let s = cast_from(&s, P0, f, vec![Target::Object(object)], Payment::default()).unwrap();
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    let back = s.find_on_battlefield_named(P0, "Cat Eater").unwrap();
    assert_ne!(back, object);
    assert!(s.object(back).unwrap().devoured.is_empty());
}

/// Rules 702.195 / 702.195a-b: an enduring story is for the rest of the game: it
/// stays once the permanents that gave it are gone; a player without a
/// storied permanent never gets one.
#[test]
fn an_enduring_story_lasts_the_rest_of_the_game() {
    let shatter = CardDefinition::instant(OracleId::new("test-shatter"), "Shatter", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ORI_KEEPER_OF_SONGS, CHROMATIC_SPHERE, CHROMATIC_SPHERE],
        )
        .battlefield(P1, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .card_in_hand(P0, shatter)
        .mana(P0, ManaType::Red, 1)
        .build();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-shatter"),
        vec![Target::Object(sphere)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.player(P0).enduring_story, "kept");
    assert!(!s.player(P1).enduring_story, "no storied permanent");
}

/// Rules 702.195a / 702.195c (Bifur, Melodic Rider's ruling): the story
/// comes "any time" the permanents are there, and effects are reapplied
/// before triggers are checked: a storied Dwarf whose entering gives the
/// story has its own "enters" ability trigger an additional time.
#[test]
fn an_enduring_story_gained_by_entering_applies_to_its_enters_trigger() {
    let bifur = CardDefinition::creature(
        OracleId::new("test-bifur"),
        "Test Bifur",
        "{0}",
        &["Dwarf"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::storied())
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(1))
            .with_text("When this enters, you gain 1 life."),
    )
    .with_ability(Ability::as_long_as(
        Condition::YouHaveEnduringStory,
        StaticAbility::TriggersAdditionalTime {
            sources: ObjectFilter::permanent().subtype("Dwarf").you_control(),
            cause: None,
        },
    ));
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .card_in_hand(P0, bifur)
        .build();
    let card = s.find_in_hand_named(P0, "Test Bifur").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P0).enduring_story);
    assert_eq!(s.stack.len(), 2, "the enters ability triggers twice");
}

/// Rules 702.193 / 702.193a-b / 118.7b-e: a power-up's cost is reduced by its
/// permanent's mana cost symbol by symbol: colored mana beyond the cost's
/// own reduces generic mana, and a hybrid symbol reduces the cost's same
/// hybrid symbol.
#[test]
fn power_up_reduction_symbol_by_symbol() {
    let hybrid = CardDefinition::creature(
        OracleId::new("test-hybrid-power"),
        "Hybrid Brute",
        "{1}{R/G}",
        &["Ogre"],
        2,
        2,
    )
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(ManaCost::parse("{3}{R/G}{R/G}").unwrap())],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Power-up — {3}{R/G}{R/G}: Put a +1/+1 counter on this creature."),
    );
    let red = CardDefinition::creature(
        OracleId::new("test-red-power"),
        "Red Brute",
        "{R}{R}{R}",
        &["Ogre"],
        2,
        2,
    )
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(ManaCost::parse("{2}{R}").unwrap())],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Power-up — {2}{R}: Put a +1/+1 counter on this creature."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, hybrid)
        .card_in_hand(P0, red)
        .mana(P0, ManaType::Red, 7)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    // {R}{R}{R} reduces {2}{R}: one R, then two generic: free.
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-red-power"),
        vec![],
        Payment {
            pool: Some(vec![0, 1, 2]),
            ..Payment::default()
        },
    ));
    let brute = s.find_on_battlefield_named(P0, "Red Brute").unwrap();
    let s = resolve_top(&activate(&s, P0, brute, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(brute), Some(3));
    assert_eq!(s.player(P0).mana_pool.total(), 6, "nothing paid");
    // {1}{R/G} reduces {3}{R/G}{R/G} to {2}{R/G}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-hybrid-power"),
        vec![],
        Payment {
            pool: Some(vec![0, 1]),
            ..Payment::default()
        },
    ));
    let brute = s.find_on_battlefield_named(P0, "Hybrid Brute").unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    let s = resolve_top(&activate(&s, P0, brute, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(brute), Some(3));
    assert_eq!(s.player(P0).mana_pool.total(), 1, "paid {{2}}{{R/G}}");
}

/// Draws until P0's draw step with Lorehold, the Historian (its instant and
/// sorcery cards in hand have miracle {2}) and two Mountains, `library` on
/// top; stops at the first decision.
fn miracle_draw_step(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[LOREHOLD_THE_HISTORIAN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, library)
        .build();
    advance_until(&s, |s| s.pending.is_some() || s.turn.step == Step::Draw)
}

fn miracle_payment(s: &GameState) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN))
    }
}

/// Rule 702.94a: the first card drawn this turn, with miracle, may be
/// revealed as it's drawn; its trigger then lets its owner cast it for the
/// miracle cost as the trigger resolves.
#[test]
fn miracle_reveal_then_cast_for_the_miracle_cost() {
    let s = miracle_draw_step(&[WRATH_OF_GOD, FOREST]);
    let wrath = s.find_in_hand(P0, &WRATH_OF_GOD).unwrap();
    assert!(
        matches!(&s.pending, Some(Decision::Miracle { player: P0, card, .. }) if *card == wrath),
        "asked as it's drawn: {:?}",
        s.pending
    );
    // Rule 402.3: the opponent is told of a question about the card drawn,
    // not that it has miracle, nor for which cost.
    assert!(matches!(
        s.view_for(P1).pending,
        Some(Decision::RevealDrawn { player: P0, .. })
    ));
    let words = queries::request_for(&s, Some(P1)).unwrap().words.unwrap();
    assert_eq!(
        (words.text.as_str(), words.detail),
        ("Choose whether to reveal the card as you draw it", None)
    );
    let s = option(&s, P0, 1);
    assert_eq!(s.stack.len(), 1, "the miracle trigger");
    assert_eq!(s.priority, Some(P0));
    let s = resolve_top(&s);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble {
                cost: Some(_),
                optional: true,
                ..
            },
            ..
        })
    ));
    // Rule 608.2g: a sorcery, cast in the draw step as the trigger resolves,
    // for {2} rather than {2}{W}{W}.
    let payment = miracle_payment(&s);
    let s = cast_from(&s, P0, wrath, vec![], payment).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &LOREHOLD_THE_HISTORIAN).is_some());
}

/// Rule 702.94a: the trigger allows only the miracle cost; the miracle cost
/// is available only through the trigger; declining leaves it in hand.
#[test]
fn miracle_cost_only_through_its_trigger() {
    let s = option(&miracle_draw_step(&[WRATH_OF_GOD, FOREST]), P0, 1);
    let wrath = s.find_in_hand(P0, &WRATH_OF_GOD).unwrap();
    let early = cast_from(&s, P0, wrath, vec![], miracle_payment(&s));
    assert!(early.is_err(), "not before the trigger resolves");
    let s = resolve_top(&s);
    let normal = Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
    assert!(cast_from(&s, P0, wrath, vec![], normal).is_err());
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &WRATH_OF_GOD).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Rule 702.94a: not revealing it means no trigger; a card that isn't the
/// first drawn this turn isn't offered.
#[test]
fn miracle_declined_and_only_the_first_draw() {
    let s = option(&miracle_draw_step(&[WRATH_OF_GOD, FOREST]), P0, 0);
    assert!(s.stack.is_empty());
    assert_eq!(s.priority, Some(P0));

    // The draw step's card is a land; the sorcery drawn next isn't offered.
    let s = miracle_draw_step(&[FOREST, WRATH_OF_GOD]);
    assert!(s.pending.is_none(), "a land isn't offered");
    let island = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[OPT])
        .add_to(&s);
    let island_id = island.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = advance_until(&island, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::tap(&[island_id])));
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none(), "the second draw isn't offered");
    assert!(s.find_in_hand(P0, &WRATH_OF_GOD).is_some());
}

/// Rule 702.94a: a card drawn in the middle of a resolution is offered as
/// it's drawn; the resolution goes on after the choice.
#[test]
fn miracle_during_a_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[LOREHOLD_THE_HISTORIAN, ISLAND])
        .hand(P0, &[OPT])
        .library(P0, &[WRATH_OF_GOD, FOREST])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::tap(&[island])));
    // Opt: scry 1, then draw a card.
    let s = choose(&s, P0, vec![]);
    assert!(matches!(s.pending, Some(Decision::Miracle { .. })));
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &OPT).is_some(), "Opt finished");
    assert_eq!(s.stack.len(), 1);
}

fn gift_to(p: PlayerId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Gift(p)],
        ..Payment::default()
    }
}

fn treasures(s: &GameState, p: PlayerId) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Treasure Token")
        .count()
}

/// Rules 702.174 / 702.174a / 702.174h / 702.174j: an instant with "gift a Treasure"
/// cast with the gift promised to an opponent: they create a Treasure
/// before its other instructions ("then, if you control no Treasure, draw
/// a card" sees none of yours); unpromised, no gift; promised to yourself,
/// not allowed.
#[test]
fn gift_on_an_instant_happens_first_if_promised() {
    let spell = CardDefinition::instant(OracleId::new("test-gift-spell"), "Test Gift Spell", "{0}")
        .gift(Gift::Treasure)
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_life(1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::permanent().named("Treasure Token"),
                            ),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                    Effect::gain_life(10),
                ),
            ]),
        );
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Test Gift Spell").unwrap();
    let life = s.player(P0).life;
    let g = resolve_top(&cast_from(&s, P0, card, vec![], gift_to(P1)).unwrap());
    assert_eq!(treasures(&g, P1), 1);
    assert_eq!(g.player(P0).life, life + 11, "the Treasure came first");
    let n = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(treasures(&n, P1), 0);
    assert_eq!(n.player(P0).life, life + 1);
    assert!(cast_from(&s, P0, card, vec![], gift_to(P0)).is_err());
    let twice = Payment {
        additional: vec![AdditionalCost::Gift(P1), AdditionalCost::Gift(P1)],
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, card, vec![], twice).is_err());
}

/// Rule 702.174b / 702.174e: a creature with "gift a card": "when this
/// permanent enters, if its gift cost was paid, the chosen player draws a
/// card"; a spell without gift can't promise one.
#[test]
fn gift_on_a_permanent_triggers_as_it_enters() {
    let creature = CardDefinition::creature(
        OracleId::new("test-gift-bear"),
        "Test Gift Bear",
        "{0}",
        &["Bear"],
        2,
        2,
    )
    .gift(Gift::Card);
    let s = Scenario::new()
        .card_in_hand(P0, creature)
        .hand(P0, &[SAVANNAH_LIONS])
        .library(P1, &[FOREST; 3])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Gift Bear").unwrap();
    let hand = s.player(P1).hand.len();
    let g = resolve_top(&cast_from(&s, P0, card, vec![], gift_to(P1)).unwrap());
    assert_eq!(g.stack.len(), 1, "the gift trigger");
    let g = resolve_top(&g);
    assert_eq!(g.player(P1).hand.len(), hand + 1);
    let n = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(n.stack.is_empty());
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let mut pay = gift_to(P1);
    pay.mana_sources.clear();
    assert!(cast_from(&s, P0, lions, vec![], pay).is_err(), "no gift");
}

/// Rule 702.174m: a target of a part that needs the gift promised is
/// chosen only if it was.
#[test]
fn gift_targets_are_chosen_only_if_promised() {
    let spell =
        CardDefinition::sorcery(OracleId::new("test-gift-target"), "Test Gift Target", "{0}")
            .gift(Gift::Card)
            .spell(
                vec![TargetSpec::creature().if_gift_promised()],
                Effect::when(Condition::GiftPromised, Effect::Destroy(Objects::Target(0))),
            );
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST; 2])
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Gift Target").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![Target::Object(cub)], Payment::default()).is_err(),
        "no target without the gift"
    );
    let n = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(n.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let g = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(cub)], gift_to(P1)).unwrap());
    assert!(g.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Resolves the stack, keeping each copy's targets (rule 707.10c).
fn resolve_keeping_targets(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&s),
        };
    }
    s
}

fn red_creature(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{R}",
        &["Goblin"],
        1,
        1,
    )
}

/// Rule 702.78a: conspire: tapping two untapped creatures you control that
/// share a color with the spell copies it as it's cast; a creature of
/// another color (or a tapped one) can't pay. Rule 702.78b: two instances
/// are paid separately, each copying the spell.
#[test]
fn conspire_taps_two_creatures_sharing_a_color_and_copies() {
    let spell = CardDefinition::instant(OracleId::new("test-conspire"), "Test Conspire", "{R}")
        .with_ability(Ability::conspire())
        .spell(vec![TargetSpec::player()], Effect::damage(1, 0));
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, SERRA_ANGEL])
        .permanent(P0, red_creature("Red One"))
        .permanent(P0, red_creature("Red Two"))
        .permanent(P0, red_creature("Red Three"))
        .permanent(P0, red_creature("Red Four"))
        .card_in_hand(P0, spell.clone().with_ability(Ability::conspire()))
        .card_in_hand(P0, spell)
        .build();
    let reds: Vec<ObjectId> = ["Red One", "Red Two", "Red Three", "Red Four"]
        .iter()
        .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
        .collect();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let hand: Vec<ObjectId> = s.player(P0).hand.clone();
    let (twice, once) = (hand[0], hand[1]);
    let paying = |pairs: &[&[ObjectId]]| Payment {
        additional: pairs
            .iter()
            .map(|p| AdditionalCost::Conspire(p.to_vec()))
            .collect(),
        ..Payment::tap(&[mountain])
    };
    let target = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, once, target.clone(), paying(&[&[reds[0], angel]])).is_err(),
        "Serra Angel is white"
    );
    assert!(
        cast_from(&s, P0, once, target.clone(), paying(&[&[reds[0]]])).is_err(),
        "two creatures"
    );
    assert!(
        cast_from(
            &s,
            P0,
            once,
            target.clone(),
            paying(&[&[reds[0], reds[1]], &[reds[2], reds[3]]])
        )
        .is_err(),
        "one instance"
    );
    let c = cast_from(&s, P0, once, target.clone(), paying(&[&[reds[0], reds[1]]])).unwrap();
    assert!(c.object(reds[0]).unwrap().tapped && c.object(reds[1]).unwrap().tapped);
    assert_eq!(c.stack.len(), 2, "the conspire trigger");
    let c = resolve_keeping_targets(&c);
    assert_eq!(c.player(P1).life, 18, "the spell and its copy");
    let t = cast_from(
        &s,
        P0,
        twice,
        target,
        paying(&[&[reds[0], reds[1]], &[reds[2], reds[3]]]),
    )
    .unwrap();
    assert_eq!(t.stack.len(), 3, "two conspire triggers");
    let t = resolve_keeping_targets(&t);
    assert_eq!(t.player(P1).life, 17);
}

/// Rule 702.33a: a kicker cost that isn't only mana ("Kicker—{1},
/// Sacrifice a creature"): kicking pays the mana and the sacrifice named in
/// the payment; not kicking, a named sacrifice is refused.
#[test]
fn kicker_with_a_cost_that_isnt_only_mana() {
    let spell = CardDefinition::instant(OracleId::new("test-kicker-sac"), "Test Kicker Sac", "{0}")
        .with_ability(Ability::kicker_with(vec![
            Cost::Mana(ManaCost::parse("{1}").unwrap()),
            Cost::SacrificeMatching(ObjectFilter::creature()),
        ]))
        .spell(
            vec![],
            Effect::if_else(
                Condition::Kicked,
                Effect::gain_life(5),
                Effect::gain_life(1),
            ),
        );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SAVANNAH_LIONS])
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Kicker Sac").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let life = s.player(P0).life;
    let pay = |extra: Vec<AdditionalCost>, lands: &[ObjectId]| Payment {
        additional: extra,
        ..Payment::tap(lands)
    };
    let kick = AdditionalCost::Kicker { times: 1 };
    assert!(
        cast_from(&s, P0, card, vec![], pay(vec![kick.clone()], &[forest])).is_err(),
        "nothing sacrificed"
    );
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            pay(vec![kick.clone(), AdditionalCost::Sacrifice(lions)], &[])
        )
        .is_err(),
        "{{1}} unpaid"
    );
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            pay(vec![AdditionalCost::Sacrifice(lions)], &[])
        )
        .is_err(),
        "a sacrifice without kicking"
    );
    let k = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            pay(vec![kick, AdditionalCost::Sacrifice(lions)], &[forest]),
        )
        .unwrap(),
    );
    assert!(k.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(k.player(P0).life, life + 5);
    let n = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(n.player(P0).life, life + 1);
}

/// The equip ability's index among the Equipment's abilities.
fn equip_index(s: &GameState, equipment: ObjectId) -> usize {
    s.abilities_of(equipment)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .unwrap()
}

/// Rule 702.6a with a cost that isn't only mana ("Equip—{1}, Pay 2
/// life"): activated like any equip, at sorcery speed, paying life too.
#[test]
fn equip_with_a_cost_that_isnt_only_mana() {
    let gear = CardDefinition::artifact(OracleId::new("test-life-gear"), "Test Life Gear", "{0}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip_with(
            vec![
                Cost::Mana(ManaCost::parse("{1}").unwrap()),
                Cost::PayLife(2),
            ],
            "{1}, Pay 2 life",
            false,
        ));
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS])
        .permanent(P0, gear)
        .build();
    let gear = s.find_on_battlefield_named(P0, "Test Life Gear").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let index = equip_index(&s, gear);
    let life = s.player(P0).life;
    let s = activate(
        &s,
        P0,
        gear,
        index,
        vec![Target::Object(lions)],
        Payment::tap(&[plains]),
    )
    .unwrap();
    assert_eq!(s.player(P0).life, life - 2);
    let s = resolve_top(&s);
    assert_eq!(s.object(gear).unwrap().attached_to, Some(lions));
}

/// Rules 702.29a / 614.1a: "if a card that has a cycling ability would be
/// put into your graveyard from anywhere and it wasn't cycled, exile it
/// instead": cycled, it goes to the graveyard; discarded otherwise, it's
/// exiled.
#[test]
fn rule_702_29a_a_card_that_was_cycled() {
    let sarcophagus =
        CardDefinition::artifact(OracleId::new("test-sarcophagus"), "Test Sarcophagus", "{0}")
            .with_ability(Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::in_zone(FilterZone::Any)
                        .you_own()
                        .with_keyword_ability(KeywordAbility::Cycling, true)
                        .being_cycled(false),
                },
                instead: Instead::Exile,
            }));
    let s = Scenario::new()
        .permanent(P0, sarcophagus)
        .hand(P0, &[LONELY_SANDBAR, LONELY_SANDBAR, MIND_ROT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .build();
    let card = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let i = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &LONELY_SANDBAR).is_some(), "cycled");
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let hand = s.player(P0).hand.clone();
        let sandbar = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
        let other = *hand.iter().find(|id| **id != sandbar).unwrap();
        choose(&s, P0, vec![sandbar, other])
    } else {
        s
    };
    exiled(&s, &LONELY_SANDBAR);
    assert_eq!(
        s.player(P0)
            .graveyard
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Lonely Sandbar")
            .count(),
        1,
        "only the cycled one"
    );
}

/// Rules 118.9 / 702.29a: "you may pay {0} rather than pay cycling costs":
/// cycling for {0} (`AlternativeCost::Allowed`) still discards the card
/// (the discard isn't part of the cycling cost); without paying the
/// alternative, the mana is needed.
#[test]
fn rule_118_9_an_alternative_cycling_cost() {
    let perspectives = CardDefinition::enchantment(
        OracleId::new("test-perspectives"),
        "Test Perspectives",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::alternative_activation_cost(
        KeywordAbility::Cycling,
        "{0}",
    )));
    let s = Scenario::new()
        .permanent(P0, perspectives)
        .hand(P0, &[LONELY_SANDBAR])
        .unknown_library(P0, 5)
        .build();
    let card = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let i = ability_index(&s, card, "cycling");
    assert!(activate(&s, P0, card, i, vec![], Payment::default()).is_err());
    let free = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&activate(&s, P0, card, i, vec![], free).unwrap());
    assert!(
        s.find_in_graveyard(P0, &LONELY_SANDBAR).is_some(),
        "discarded"
    );
    assert_eq!(s.player(P0).hand.len(), hand, "one discarded, one drawn");
}

/// Rule 118.9: "you may pay {0} rather than pay the equip cost of the
/// first equip ability you activate each turn": the first equip this turn
/// may be activated for {0} (`AlternativeCost::Allowed`), the second
/// can't; without the static ability, no alternative cost.
#[test]
fn equip_alternative_cost_for_the_first_equip_each_turn() {
    let quartermaster = CardDefinition::enchantment(
        OracleId::new("test-quartermaster"),
        "Test Quartermaster",
        "{0}",
    )
    .with_ability(Ability::Static(
        StaticAbility::alternative_activation_cost(KeywordAbility::Equip, "{0}").first_each_turn(),
    ));
    let gear = || {
        CardDefinition::artifact(OracleId::new("test-heavy-gear"), "Test Heavy Gear", "{0}")
            .with_subtypes(&["Equipment"])
            .with_ability(Ability::equip("{3}"))
    };
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .permanent(P0, quartermaster)
        .permanent(P0, gear())
        .permanent(P0, gear())
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let gears: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Test Heavy Gear")
        .collect();
    let index = equip_index(&s, gears[0]);
    let free = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            gears[0],
            index,
            vec![Target::Object(lions)],
            Payment::default()
        )
        .is_err(),
        "{{3}} unpaid"
    );
    let s1 = activate(
        &s,
        P0,
        gears[0],
        index,
        vec![Target::Object(lions)],
        free.clone(),
    )
    .unwrap();
    let s1 = resolve_top(&s1);
    assert_eq!(s1.object(gears[0]).unwrap().attached_to, Some(lions));
    assert!(
        activate(
            &s1,
            P0,
            gears[1],
            index,
            vec![Target::Object(lions)],
            free.clone()
        )
        .is_err(),
        "only the first equip ability each turn"
    );
    let plain = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .permanent(P0, gear())
        .build();
    let g = plain
        .find_on_battlefield_named(P0, "Test Heavy Gear")
        .unwrap();
    let l = plain.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(activate(&plain, P0, g, index, vec![Target::Object(l)], free).is_err());
}

/// Rules 118.9 / 702.193a: "you may pay {0} rather than pay the power-up
/// cost of the first power-up ability you activate during each of your
/// turns": the first power-up on your turn may be activated for {0}, whole
/// costs replaced; the second can't, nor one on another player's turn.
#[test]
fn power_up_alternative_cost_for_the_first_power_up_of_your_turn() {
    let spirit = CardDefinition::enchantment(OracleId::new("test-spirit"), "Test Spirit", "{0}")
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::YourTurn,
            ability: Box::new(
                StaticAbility::alternative_activation_cost(KeywordAbility::PowerUp, "{0}")
                    .first_each_turn(),
            ),
        }));
    let hero = || {
        CardDefinition::creature(
            OracleId::new("test-hero"),
            "Test Hero",
            "{1}",
            &["Hero"],
            2,
            2,
        )
        .with_ability(
            Ability::power_up(
                vec![
                    Cost::Mana(ManaCost::parse("{5}").unwrap()),
                    Cost::PayLife(3),
                ],
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Power-up — {5}, Pay 3 life: Put a +1/+1 counter on this creature."),
        )
    };
    let position = || {
        Scenario::new()
            .permanent(P0, spirit.clone())
            .permanent(P0, hero())
            .permanent(P0, hero())
    };
    let heroes = |s: &GameState| -> Vec<ObjectId> {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Test Hero")
            .collect()
    };
    let free = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let s = position().build();
    let ids = heroes(&s);
    assert!(activate(&s, P0, ids[0], 0, vec![], Payment::default()).is_err());
    let s = resolve_top(&activate(&s, P0, ids[0], 0, vec![], free.clone()).unwrap());
    assert_eq!(s.power(ids[0]), Some(3));
    assert_eq!(s.player(P0).life, 20, "the whole cost was replaced");
    assert!(
        activate(&s, P0, ids[1], 0, vec![], free.clone()).is_err(),
        "only the first power-up ability each turn"
    );
    let s = position().active_player(P1).build();
    let s = act(&s, GameAction::pass(P1));
    let ids = heroes(&s);
    assert!(
        activate(&s, P0, ids[0], 0, vec![], free).is_err(),
        "only during your turn"
    );
}

// ----- Bargain (rule 702.166) ------------------------------------------------

/// A {0} instant with bargain: "You gain 1 life. If this spell was
/// bargained, you gain 3 life instead."
fn bargain_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-bargain"), "Test Bargain", "{0}")
        .with_ability(Ability::bargain())
        .spell(
            vec![],
            Effect::if_else(
                Condition::bargained(),
                Effect::gain_life(3),
                Effect::gain_life(1),
            ),
        )
}

fn bargained(sacrifice: ObjectId) -> Payment {
    Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(sacrifice),
        ],
        ..Payment::default()
    }
}

fn cast_bargain(s: &GameState, payment: Payment) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand_named(P0, "Test Bargain").unwrap();
    cast_from(s, P0, card, vec![], payment)
}

/// Rules 702.166 / 702.166a-b: bargain is an optional additional cost, sacrificing
/// an artifact, enchantment or token; paying it makes the spell
/// "bargained". Not paying it is allowed.
#[test]
fn bargain_sacrifices_an_artifact_enchantment_or_token() {
    let token = CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAINPORT_BELL, PACIFISM, BEAR_CUB])
        .permanent(P0, token)
        .card_in_hand(P0, bargain_spell())
        .build();
    let plain = resolve_top(&cast_bargain(&s, Payment::default()).unwrap());
    assert_eq!(plain.player(P0).life, 21, "not bargained");
    for name in ["Fountainport Bell", "Pacifism", "Goblin Token"] {
        let id = s.find_on_battlefield_named(P0, name).unwrap();
        let cast = cast_bargain(&s, bargained(id)).unwrap();
        assert!(cast.object(id).is_none(), "{name} sacrificed as it's cast");
        assert_eq!(
            resolve_top(&cast).player(P0).life,
            23,
            "bargained with {name}"
        );
    }
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_bargain(&s, bargained(bear)).is_err(),
        "a nontoken creature can't pay it"
    );
    let nothing = Payment {
        additional: vec![AdditionalCost::OptionalCost],
        ..Payment::default()
    };
    assert!(
        cast_bargain(&s, nothing).is_err(),
        "bargaining needs a sacrifice"
    );
}

/// Rule 702.166a: only a permanent you control can be sacrificed.
#[test]
fn bargain_cannot_sacrifice_an_opponents_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[FOUNTAINPORT_BELL])
        .card_in_hand(P0, bargain_spell())
        .build();
    let bell = s.find_on_battlefield(P1, &FOUNTAINPORT_BELL).unwrap();
    assert!(cast_bargain(&s, bargained(bell)).is_err());
}

/// Rules 601.2b / 601.2f / 702.166b-c: "This spell costs {1} less to cast if
/// it's bargained" (an ability linked to its bargain ability): the intention to pay the bargain cost is declared
/// before the total cost is determined, so the reduction sees it.
#[test]
fn a_bargained_spell_can_cost_less() {
    let spell = CardDefinition::instant(OracleId::new("test-bargain"), "Test Bargain", "{1}{U}")
        .with_ability(Ability::bargain())
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::bargained()),
        })
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .mana(P0, ManaType::Blue, 1)
        .card_in_hand(P0, spell)
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    assert!(
        cast_bargain(&s, Payment::from_pool()).is_err(),
        "{{1}}{{U}} unbargained"
    );
    let payment = Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(bell),
        ],
        ..Payment::from_pool()
    };
    let s = cast_bargain(&s, payment).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rule 702.166d: a target of a part that has its effect only if the spell
/// was bargained is chosen only if it was ("If this spell was bargained,
/// target creature gets +3/+3").
#[test]
fn a_target_that_needs_the_spell_bargained_is_chosen_only_then() {
    let spell = CardDefinition::instant(OracleId::new("test-bargain"), "Test Bargain", "{0}")
        .with_ability(Ability::bargain())
        .spell(
            vec![TargetSpec::creature().if_bargained()],
            Effect::seq(vec![
                Effect::when(Condition::bargained(), Effect::pump(0, 3, 3)),
                Effect::gain_life(1),
            ]),
        );
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAINPORT_BELL, GRIZZLY_BEARS])
        .card_in_hand(P0, spell)
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Bargain").unwrap();
    // Not bargained: cast as if it had no target.
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "no target to choose"
    );
    let plain = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(plain.player(P0).life, 21);
    assert_eq!(plain.characteristics(bears).unwrap().power, Some(2));
    // Bargained: the target is chosen.
    assert!(cast_from(&s, P0, card, vec![], bargained(bell)).is_err());
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(bears)], bargained(bell)).unwrap(),
    );
    assert_eq!(s.characteristics(bears).unwrap().power, Some(5));
    // The client is offered it only when bargaining.
    let s0 = Scenario::new()
        .battlefield(P0, &[FOUNTAINPORT_BELL, GRIZZLY_BEARS])
        .card_in_hand(P0, bargain_spell_with_target())
        .build();
    let card = s0.find_in_hand_named(P0, "Test Bargain").unwrap();
    let plain = queries::target_options(&s0, P0, &queries::TargetQuery::spell(card)).unwrap();
    assert!(plain.is_empty());
    let with = queries::target_options(
        &s0,
        P0,
        &queries::TargetQuery::spell(card).optional_cost(true),
    )
    .unwrap();
    assert_eq!(with.len(), 1);
}

fn bargain_spell_with_target() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-bargain"), "Test Bargain", "{0}")
        .with_ability(Ability::bargain())
        .spell(
            vec![TargetSpec::creature().if_bargained()],
            Effect::when(Condition::bargained(), Effect::pump(0, 3, 3)),
        )
}

/// Rule 702.6a with 602.2b / 118.7a: "equip abilities you activate that
/// target this creature cost {2} less to activate": only an equip ability
/// targeting it, not one targeting another creature, and not another
/// activated ability.
#[test]
fn equip_cost_reduction_for_equip_abilities_targeting_this_creature() {
    let brute =
        CardDefinition::creature(OracleId::new("test-brute"), "Test Brute", "{0}", &[], 2, 1)
            .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
                targeting: Some(ObjectFilter::permanent().this()),
                equipment: None,
                amount: 2,
            }));
    let gear = CardDefinition::artifact(OracleId::new("test-gear"), "Test Gear", "{0}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{3}"))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, brute)
        .permanent(P0, gear)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let brute = s.find_on_battlefield_named(P0, "Test Brute").unwrap();
    let gear = s.find_on_battlefield_named(P0, "Test Gear").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let index = equip_index(&s, gear);
    let equip = |target| {
        activate(
            &s,
            P0,
            gear,
            index,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(equip(lions).is_err(), "{{3}} for another creature");
    let s1 = resolve_top(&equip(brute).unwrap());
    assert_eq!(s1.object(gear).unwrap().attached_to, Some(brute));
    let other = s.abilities_of(gear).len() - 1;
    let other = (0..=other).find(|i| *i != index).unwrap();
    assert!(
        activate(&s, P0, gear, other, vec![], Payment::from_pool()).is_err(),
        "not an equip ability: still {{2}}"
    );
}

/// Rules 702.6a / 602.2b / 118.7a: "This Equipment's equip abilities cost
/// {2} less to activate": only its own equip abilities, not another
/// Equipment's.
#[test]
fn equip_cost_reduction_for_this_equipments_equip_abilities() {
    let gear = |name: &str| {
        CardDefinition::artifact(OracleId::new(name), name, "{0}")
            .with_subtypes(&["Equipment"])
            .with_ability(Ability::equip("{3}"))
    };
    let cheap =
        gear("test-cheap-gear").with_ability(Ability::Static(StaticAbility::EquipCostReduction {
            targeting: None,
            equipment: Some(ObjectFilter::permanent().this()),
            amount: 2,
        }));
    let s = Scenario::new()
        .permanent(P0, cheap)
        .permanent(P0, gear("test-other-gear"))
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cheap = s.find_on_battlefield_named(P0, "test-cheap-gear").unwrap();
    let other = s.find_on_battlefield_named(P0, "test-other-gear").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let equip = |gear| {
        activate(
            &s,
            P0,
            gear,
            equip_index(&s, gear),
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
    };
    assert!(equip(other).is_err(), "{{3}} for the other Equipment");
    let s = resolve_top(&equip(cheap).unwrap());
    assert_eq!(s.object(cheap).unwrap().attached_to, Some(lions));
}

/// Rules 702.182 / 702.182a: job select: "When this Equipment enters, create a 1/1
/// colorless Hero creature token, then attach this Equipment to it."
#[test]
fn job_select_creates_a_hero_and_attaches_to_it() {
    let gear = CardDefinition::artifact(OracleId::new("test-job-gear"), "Test Job Gear", "{0}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::job_select())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::equip("{3}"));
    let s = Scenario::new().card_in_hand(P0, gear).build();
    let card = s.player(P0).hand[0];
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the job select trigger");
    let s = resolve_top(&s);
    let gear = s.find_on_battlefield_named(P0, "Test Job Gear").unwrap();
    let hero = s.find_on_battlefield_named(P0, "Hero Token").unwrap();
    let chars = s.characteristics(hero).unwrap();
    assert!(chars.has_subtype("Hero") && chars.colors.is_empty());
    assert_eq!(s.object(gear).unwrap().attached_to, Some(hero));
    assert_eq!(s.power(hero), Some(2));
    assert_eq!(s.toughness(hero), Some(1));
}

/// Rule 702.182a: the Hero is created even if the Equipment has left the
/// battlefield by the time the ability resolves; nothing is attached.
#[test]
fn job_select_still_creates_the_hero_if_the_equipment_left() {
    let gear = CardDefinition::artifact(OracleId::new("test-job-gear"), "Test Job Gear", "{0}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::job_select());
    let s = Scenario::new()
        .card_in_hand(P0, gear)
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let gear = s.find_on_battlefield_named(P0, "Test Job Gear").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(gear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Test Job Gear").is_none());
    assert!(s.find_on_battlefield_named(P0, "Hero Token").is_some());
}

/// "Test Hideout": a land with Hideaway 2 and "{T}: Add {C}."
fn hideout() -> CardDefinition {
    CardDefinition::land(OracleId::new("test-hideout"), "Test Hideout")
        .with_ability(Ability::hideaway(2))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}

/// Rules 702.75 / 702.75a / 406.3 / 607.2a: hideaway N looks at the top N cards as
/// the permanent enters, exiles one face down with it (its linked
/// abilities find it as `Objects::ExiledWithThis`) and puts the rest on
/// the bottom; the exiled card may be looked at by the player who controls
/// the permanent that exiled it, and by nobody else. Once that permanent is
/// gone, only a player who already looked at it may keep looking (406.3).
#[test]
fn hideaway_exiles_a_card_face_down_its_controller_may_look_at() {
    let s = Scenario::new()
        .card_in_hand(P0, hideout())
        .library(P0, &[BEAR_CUB, MOUNTAIN, ISLAND])
        .hand(P1, &[])
        .build();
    let land = s.find_in_hand_named(P0, "Test Hideout").unwrap();
    let s = act(&s, GameAction::play_land(P0, land).build());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the top two");
    let bear = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bear]);
    let exiled = s.exile[0];
    assert!(s.object(exiled).unwrap().face_down);
    assert!(s.visible_to(exiled, P0));
    assert!(!s.visible_to(exiled, P1));
    let hideout = s.find_on_battlefield_named(P0, "Test Hideout").unwrap();
    assert_eq!(s.object(hideout).unwrap().exiled_with, vec![exiled]);
    // Rule 702.75b: hideaway N no longer makes the permanent enter tapped.
    assert!(!s.object(hideout).unwrap().tapped);
    // The rest on the bottom: Island is now on top, Mountain below it.
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Island"
    );
}

/// Rule 702.75a: the look permission belongs to whoever controls the
/// permanent that exiled the card, not to whoever looked at it: with the
/// permanent under its controller's control the card stays visible to
/// them even after an effect that let them look ends.
#[test]
fn hideaway_look_permission_follows_the_permanents_controller() {
    let s = Scenario::new()
        .card_in_hand(P0, hideout())
        .library(P0, &[BEAR_CUB, MOUNTAIN])
        .build();
    let land = s.find_in_hand_named(P0, "Test Hideout").unwrap();
    let s = act(&s, GameAction::play_land(P0, land).build());
    let s = resolve_top(&s);
    let bear = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bear]);
    let exiled = s.exile[0];
    let hideout = s.find_on_battlefield_named(P0, "Test Hideout").unwrap();
    // Taken away from the one who looked (as if control changed): the
    // permission moves with the permanent.
    let mut moved = s.clone();
    moved.object_mut(exiled).unwrap().revealed.clear();
    assert!(moved.visible_to(exiled, P0), "P0 controls the hideout");
    moved.object_mut(hideout).unwrap().controller = P1;
    assert!(moved.visible_to(exiled, P1), "P1 controls it now");
    assert!(!moved.visible_to(exiled, P0));
}

/// Rule 702.174c: "whenever you give a gift" triggers as an instant or
/// sorcery of yours whose gift was promised resolves, and as the gift
/// triggered ability of your permanent resolves; not for an unpromised
/// gift, nor for an opponent's.
#[test]
fn giving_a_gift_triggers_whenever_you_give_a_gift() {
    let watcher = CardDefinition::creature(
        OracleId::new("test-gift-watcher"),
        "Test Gift Watcher",
        "{0}",
        &["Hamster"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::gives_gift(Who::You), vec![], Effect::gain_life(5))
            .with_text("Whenever you give a gift, you gain 5 life."),
    );
    let spell = CardDefinition::sorcery(
        OracleId::new("test-gift-sorcery"),
        "Test Gift Sorcery",
        "{0}",
    )
    .gift(Gift::Card)
    .spell(vec![], Effect::gain_life(1));
    let bear = CardDefinition::creature(
        OracleId::new("test-gift-bear-2"),
        "Test Gift Bear Two",
        "{0}",
        &["Bear"],
        2,
        2,
    )
    .gift(Gift::Card);
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, spell)
        .card_in_hand(P0, bear)
        .library(P1, &[FOREST; 4])
        .build();
    let life = s.player(P0).life;
    let sorcery = s.find_in_hand_named(P0, "Test Gift Sorcery").unwrap();
    let g = resolve_top(&cast_from(&s, P0, sorcery, vec![], gift_to(P1)).unwrap());
    assert_eq!(g.stack.len(), 1, "the gift was given");
    let g = resolve_top(&g);
    assert_eq!(g.player(P0).life, life + 6);
    let n = resolve_top(&cast_from(&s, P0, sorcery, vec![], Payment::default()).unwrap());
    assert!(n.stack.is_empty(), "no gift promised, none given");
    assert_eq!(n.player(P0).life, life + 1);
    // A permanent's gift: its trigger resolving gives the gift.
    let bear = s.find_in_hand_named(P0, "Test Gift Bear Two").unwrap();
    let b = resolve_top(&cast_from(&s, P0, bear, vec![], gift_to(P1)).unwrap());
    assert_eq!(b.stack.len(), 1, "the gift trigger");
    assert_eq!(b.player(P0).life, life);
    let b = resolve_top(&b);
    assert_eq!(b.stack.len(), 1, "whenever you give a gift");
    let b = resolve_top(&b);
    assert_eq!(b.player(P0).life, life + 5);
}

/// Rule 702.174c: an opponent giving a gift isn't "you".
#[test]
fn an_opponents_gift_isnt_yours() {
    let watcher = CardDefinition::creature(
        OracleId::new("test-gift-watcher"),
        "Test Gift Watcher",
        "{0}",
        &["Hamster"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::gives_gift(Who::You), vec![], Effect::gain_life(5))
            .with_text("Whenever you give a gift, you gain 5 life."),
    );
    let spell = CardDefinition::sorcery(
        OracleId::new("test-gift-sorcery"),
        "Test Gift Sorcery",
        "{0}",
    )
    .gift(Gift::Card)
    .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, watcher)
        .card_in_hand(P1, spell)
        .library(P0, &[FOREST; 4])
        .build();
    let sorcery = s.find_in_hand_named(P1, "Test Gift Sorcery").unwrap();
    let g = resolve_top(&cast_from(&s, P1, sorcery, vec![], gift_to(P0)).unwrap());
    assert!(g.stack.is_empty());
}

fn offspring_bear(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &["Bear"],
        3,
        3,
    )
    .offspring("{2}")
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.card.name == name
        })
        .collect()
}

/// Rules 702.175 / 702.175a / 601.2f / 707.9b: "Offspring {2}": paying the additional
/// {2} as it's cast makes its "when this enters" trigger create a 1/1
/// token copy of it; the copy's own offspring wasn't paid, so it doesn't
/// trigger. Unpaid, nothing triggers; the cost is part of the total cost.
#[test]
fn offspring_paid_creates_a_one_one_token_copy() {
    let s = Scenario::new()
        .card_in_hand(P0, offspring_bear("Offspring Bear"))
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Offspring Bear").unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Offspring(0)],
        ..Payment::default()
    };
    let g = resolve_top(&cast_from(&s, P0, card, vec![], paid.clone()).unwrap());
    assert_eq!(g.stack.len(), 1, "the offspring trigger");
    assert_eq!(g.player(P0).mana_pool.total(), 0, "paid {{1}} and {{2}}");
    let g = resolve_top(&g);
    let tokens = tokens_named(&g, P0, "Offspring Bear");
    assert_eq!(tokens.len(), 1);
    assert_eq!(g.power(tokens[0]), Some(1));
    assert_eq!(g.toughness(tokens[0]), Some(1));
    assert!(g.stack.is_empty(), "the token's offspring wasn't paid");
    let n = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(n.stack.is_empty(), "unpaid, no trigger");
    assert_eq!(n.player(P0).mana_pool.total(), 2);
    // Not enough mana for the offspring cost.
    let poor = Scenario::new()
        .card_in_hand(P0, offspring_bear("Offspring Bear"))
        .mana(P0, ManaType::Green, 2)
        .build();
    let poor_card = poor.find_in_hand_named(P0, "Offspring Bear").unwrap();
    assert!(cast_from(&poor, P0, poor_card, vec![], paid).is_err());
    // An instance it doesn't have.
    let bad = Payment {
        additional: vec![AdditionalCost::Offspring(1)],
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, card, vec![], bad).is_err());
}

/// Rules 608.2h / 111.12: if the creature leaves the battlefield before the
/// offspring trigger resolves, the token is a copy of it as it last
/// existed there.
#[test]
fn offspring_copies_the_creature_as_it_last_existed() {
    let s = Scenario::new()
        .card_in_hand(P0, offspring_bear("Offspring Bear"))
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Offspring Bear").unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Offspring(0)],
        ..Payment::default()
    };
    let g = resolve_top(&cast_from(&s, P0, card, vec![], paid).unwrap());
    let bear = g.find_on_battlefield_named(P0, "Offspring Bear").unwrap();
    let g = act(&g, GameAction::pass(P0));
    let g = cast(
        &g,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let g = resolve_top(&g);
    assert!(
        g.find_on_battlefield_named(P0, "Offspring Bear").is_none(),
        "it died"
    );
    let g = resolve_top(&g);
    let tokens = tokens_named(&g, P0, "Offspring Bear");
    assert_eq!(tokens.len(), 1, "copied from last known information");
    assert_eq!(g.power(tokens[0]), Some(1));
}

/// Rules 610.5 / 702.175a-b: "Creature spells you cast gain offspring {2}
/// as you cast them": payable as the spell is cast, beside one it has; the
/// creature keeps the triggered ability even when what gave it is gone, and
/// the token (which copies the copiable values) doesn't have it.
#[test]
fn offspring_a_static_ability_gives_a_spell() {
    let singer = CardDefinition::creature(
        OracleId::new("test-singer"),
        "Singer",
        "{2}",
        &["Bird"],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        ability: Box::new(Ability::Offspring(ManaCost::parse("{2}").unwrap())),
    }));
    let s = Scenario::new()
        .permanent(P0, singer)
        .hand(P0, &[BEAR_CUB])
        .card_in_hand(P0, offspring_bear("Offspring Bear"))
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 5)
        .mana(P1, ManaType::Red, 2)
        .build();
    let paying = |which: &[usize]| Payment {
        additional: which
            .iter()
            .map(|i| AdditionalCost::Offspring(*i))
            .collect(),
        ..Payment::default()
    };
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let info = mtg_engine::queries::cast_info(&s, cub, false).unwrap();
    assert_eq!(info.offspring, vec!["{2}".to_string()]);
    let g = cast_from(&s, P0, cub, vec![], paying(&[0])).unwrap();
    assert_eq!(g.player(P0).mana_pool.total(), 1, "{{1}}{{G}} and {{2}}");
    let g = act(&g, GameAction::pass(P0));
    // What gave it dies before the creature enters.
    let singer = g.find_on_battlefield_named(P0, "Singer").unwrap();
    let mut g = g;
    for _ in 0..2 {
        let at = vec![Target::Object(singer)];
        g = cast(&g, P1, &LIGHTNING_BOLT, at, Payment::from_pool());
    }
    let g = resolve_top(&resolve_top(&g));
    assert!(g.find_on_battlefield_named(P0, "Singer").is_none());
    let g = resolve_top(&g);
    assert_eq!(g.stack.len(), 1, "the offspring trigger");
    let g = resolve_top(&g);
    let tokens = tokens_named(&g, P0, "Bear Cub");
    assert_eq!(tokens.len(), 1);
    assert_eq!(g.power(tokens[0]), Some(1));
    assert!(g.ability_list(tokens[0]).is_empty());

    // Rule 702.175b: with its own, it has two, each paid on its own.
    let bear = s.find_in_hand_named(P0, "Offspring Bear").unwrap();
    let info = mtg_engine::queries::cast_info(&s, bear, false).unwrap();
    assert_eq!(info.offspring.len(), 2);
    assert!(cast_from(&s, P0, bear, vec![], paying(&[2])).is_err());
    let g = cast_from(&s, P0, bear, vec![], paying(&[0, 1])).unwrap();
    assert_eq!(g.player(P0).mana_pool.total(), 0);
    let g = resolve_stack(&g);
    assert_eq!(tokens_named(&g, P0, "Offspring Bear").len(), 2);
    let g = resolve_stack(&cast_from(&s, P0, bear, vec![], paying(&[1])).unwrap());
    assert_eq!(tokens_named(&g, P0, "Offspring Bear").len(), 1);
}

/// Rule 702.175b: each instance of offspring is paid separately and
/// triggers only on its own payment.
#[test]
fn each_offspring_instance_triggers_on_its_own_payment() {
    let twice = offspring_bear("Twin Bear").offspring("{1}");
    let s = Scenario::new()
        .card_in_hand(P0, twice)
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Twin Bear").unwrap();
    let second = Payment {
        additional: vec![AdditionalCost::Offspring(1)],
        ..Payment::default()
    };
    let g = resolve_top(&cast_from(&s, P0, card, vec![], second).unwrap());
    assert_eq!(g.stack.len(), 1, "only the second instance triggers");
    assert_eq!(g.player(P0).mana_pool.total(), 2, "paid {{1}} and {{1}}");
    let both = Payment {
        additional: vec![AdditionalCost::Offspring(0), AdditionalCost::Offspring(1)],
        ..Payment::default()
    };
    let g = resolve_top(&cast_from(&s, P0, card, vec![], both).unwrap());
    assert_eq!(g.stack.len(), 2);
    let twice_paid = Payment {
        additional: vec![AdditionalCost::Offspring(0), AdditionalCost::Offspring(0)],
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, card, vec![], twice_paid).is_err());
}

/// A 6/6 enchantment creature Avatar with "Impending 2—{1}{W}" and "when
/// this permanent enters, you gain 2 life".
fn impending_overlord() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-overlord"),
        "Test Overlord",
        "{5}{W}{W}",
        &["Avatar", "Horror"],
        6,
        6,
    )
    .also_type(CardType::Enchantment)
    .impending(2, "{1}{W}")
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(2))
            .with_text("When this permanent enters, you gain 2 life."),
    )
}

fn time_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("time".into()))
}

/// Rules 702.176 / 702.176a: cast for its impending cost, the spell keeps its mana
/// value (118.9c) and is still a creature spell; the permanent enters with N
/// time counters and isn't a creature while it has one (613.1d: it keeps its
/// other types, but not its creature types, 205.1a); its enters ability
/// triggers; each of your
/// end steps removes a time counter (an intervening "if", 603.4), and with
/// the last one gone it's a creature.
#[test]
fn impending_enters_with_time_counters_and_is_not_a_creature() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .card_in_hand(P0, impending_overlord())
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Overlord").unwrap();
    let paid = Payment {
        alternative: Some(AlternativeCost::Impending),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![], paid).unwrap();
    let spell = s.stack[0].source_object();
    let on_stack = s.characteristics(spell).unwrap();
    assert_eq!(on_stack.mana_value(), 7, "118.9c");
    assert!(on_stack.is_creature(), "still a creature spell");
    let s = resolve_top(&s);
    let overlord = s.find_on_battlefield_named(P0, "Test Overlord").unwrap();
    assert_eq!(time_counters(&s, overlord), 2);
    let c = s.characteristics(overlord).unwrap();
    assert!(
        !c.is_creature(),
        "not a creature while it has a time counter"
    );
    assert!(c.types.contains(&CardType::Enchantment));
    assert!(
        c.subtypes.is_empty(),
        "205.1a: its creature types go with the creature type"
    );
    assert_eq!(s.stack.len(), 1, "its enters ability triggers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    // Its controller's end step: one counter off.
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(time_counters(&s, overlord), 1);
    assert!(!s.characteristics(overlord).unwrap().is_creature());
    // Not on the opponent's end step; the last one on the next of yours.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::End && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(time_counters(&s, overlord), 0);
    assert!(s.characteristics(overlord).unwrap().is_creature());
    assert!(s.characteristics(overlord).unwrap().has_subtype("Avatar"));
    assert_eq!(s.power(overlord), Some(6));
    // No time counter: nothing triggers any more.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number == 5 && s.turn.step == Step::End
    });
    assert!(s.stack.is_empty());
}

/// Rule 702.176a: cast for its mana cost, it's a creature with no time
/// counters; time counters put on it some other way don't stop it being a
/// creature (its impending cost wasn't paid).
#[test]
fn impending_not_paid_is_an_ordinary_creature() {
    let s = Scenario::new()
        .card_in_hand(P0, impending_overlord())
        .mana(P0, ManaType::White, 7)
        .build();
    let card = s.find_in_hand_named(P0, "Test Overlord").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let overlord = s.find_on_battlefield_named(P0, "Test Overlord").unwrap();
    assert_eq!(time_counters(&s, overlord), 0);
    assert!(s.characteristics(overlord).unwrap().is_creature());
    let s = Scenario::new()
        .permanent(P0, impending_overlord())
        .counters(
            P0,
            &OracleId::new("test-overlord"),
            CounterKind::Named("time".into()),
            2,
        )
        .build();
    let overlord = s.find_on_battlefield_named(P0, "Test Overlord").unwrap();
    assert!(s.characteristics(overlord).unwrap().is_creature());
}

/// A 3/2 Ninja with "Ninjutsu {U}" and "whenever this creature attacks, you
/// gain 5 life".
fn test_ninja() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-ninja"),
        "Test Ninja",
        "{3}{U}",
        &["Human", "Ninja"],
        3,
        2,
    )
    .with_ability(Ability::ninjutsu("{U}"))
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::gain_life(5))
            .with_text("Whenever this creature attacks, you gain 5 life."),
    )
}

/// P0 attacks P1 with Bear Cub; with `blocked`, P1's Grizzly Bears blocks
/// it. Stops when P0 has priority in the declare blockers step (or, without
/// blockers declared yet, in the declare attackers step).
fn ninja_combat(blockers_declared: bool, blocked: bool) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, test_ninja())
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    if !blockers_declared {
        return s;
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = if blocked {
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        block(&s, P1, bears, cub)
    } else {
        act(&s, GameAction::declare_blockers(P1, vec![]).build())
    };
    assert_eq!(s.turn.step, Step::DeclareBlockers);
    assert_eq!(s.priority, Some(P0));
    s
}

fn ninjutsu(s: &GameState, returned: ObjectId) -> Result<GameState, InvalidAction> {
    let ninja = s.find_in_hand_named(P0, "Test Ninja").unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let index = ability_index(s, ninja, "Ninjutsu");
    activate(
        s,
        P0,
        ninja,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(returned)],
            ..Payment::tap(&[island])
        },
    )
}

/// Rules 702.49 / 702.49a-c / 508.4: ninjutsu, activated from the hand once
/// blockers are declared, returns an unblocked attacker to its owner's hand
/// as a cost, reveals the Ninja until the ability leaves the stack, and
/// puts it onto the battlefield tapped and attacking the same player; it
/// was never declared as an attacker, so its attack trigger doesn't fire,
/// and it deals its combat damage.
#[test]
fn ninjutsu_swaps_an_unblocked_attacker_for_the_ninja() {
    let s = ninja_combat(true, false);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ninja_card = s.find_in_hand_named(P0, "Test Ninja").unwrap();
    assert!(!s.visible_to(ninja_card, P1));
    let s = ninjutsu(&s, cub).unwrap();
    assert!(
        s.find_in_hand(P0, &BEAR_CUB).is_some(),
        "returned as a cost"
    );
    assert!(s.visible_to(ninja_card, P1), "revealed while on the stack");
    let s = resolve_top(&s);
    let ninja = s.find_on_battlefield_named(P0, "Test Ninja").unwrap();
    let o = s.object(ninja).unwrap();
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    assert!(s.stack.is_empty(), "it didn't attack: no attack trigger");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 702.49a: the attacker returned must be unblocked: not a blocked
/// one, and none before blockers are declared (509.1h); the ability works
/// only from the hand.
#[test]
fn ninjutsu_needs_an_unblocked_attacker() {
    let s = ninja_combat(true, true);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(ninjutsu(&s, cub).is_err(), "blocked");
    let s = ninja_combat(false, false);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(ninjutsu(&s, cub).is_err(), "no blockers declared yet");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .permanent(P0, test_ninja())
        .build();
    let ninja = s.find_on_battlefield_named(P0, "Test Ninja").unwrap();
    let index = ability_index(&s, ninja, "Ninjutsu");
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let refused = activate(
        &s,
        P0,
        ninja,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(cub)],
            ..Payment::tap(&[island])
        },
    );
    assert!(refused.is_err(), "only from the hand");
}

/// P0 and P1's combat with an unblocked Bear Cub, and a 1/3 Ninja with
/// "Commander ninjutsu {U}" put by `place`. Stops in the declare blockers
/// step.
fn commander_ninja_combat(
    place: impl FnOnce(Scenario, CardDefinition) -> Scenario,
) -> (GameState, ObjectId) {
    let ninja = CardDefinition::creature(
        OracleId::new("test-commander-ninja"),
        "Test Commander Ninja",
        "{3}{U}",
        &["Human", "Ninja"],
        1,
        3,
    )
    .with_ability(Ability::commander_ninjutsu("{U}"));
    let scenario = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, ISLAND]);
    let s = place(scenario, ninja).build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    assert_eq!(s.priority, Some(P0));
    (s, cub)
}

fn commander_ninjutsu(
    s: &GameState,
    ninja: ObjectId,
    returned: ObjectId,
) -> Result<GameState, InvalidAction> {
    activate(
        s,
        P0,
        ninja,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(returned)],
            ..Payment::tap(&[s.find_on_battlefield(P0, &ISLAND).unwrap()])
        },
    )
}

/// Rule 702.49d: commander ninjutsu works from the command zone as from the
/// hand: it puts the card onto the battlefield tapped and attacking what
/// the returned creature was, and no command tax applies (it isn't cast).
#[test]
fn commander_ninjutsu_works_from_the_hand_and_the_command_zone() {
    for in_command_zone in [true, false] {
        let (s, cub) = commander_ninja_combat(|scenario, ninja| match in_command_zone {
            true => scenario.card_in_command_zone(P0, ninja),
            false => scenario.card_in_hand(P0, ninja),
        });
        let card = match in_command_zone {
            true => s.command[0],
            false => s.player(P0).hand[0],
        };
        // What a client is told: where it works, and that it can be used.
        let info = &queries::abilities(&s, card, None)[0];
        assert!(info.from_hand && info.from_command);
        assert!(queries::can_activate(&s, P0, card, 0));
        let s = commander_ninjutsu(&s, card, cub).unwrap();
        assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
        assert!(s.visible_to(card, P1), "revealed");
        let s = resolve_top(&s);
        assert!(s.command.is_empty());
        let ninja = s
            .find_on_battlefield_named(P0, "Test Commander Ninja")
            .unwrap();
        let o = s.object(ninja).unwrap();
        assert!(o.tapped);
        assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P1).life, 19);
    }
}

/// Rule 702.49d: only from those two zones, by the card's owner; and a
/// plain ninjutsu doesn't work from the command zone (702.49a).
#[test]
fn commander_ninjutsu_works_nowhere_else() {
    let (s, cub) = commander_ninja_combat(|scenario, ninja| scenario.permanent(P0, ninja));
    let ninja = s
        .find_on_battlefield_named(P0, "Test Commander Ninja")
        .unwrap();
    assert!(commander_ninjutsu(&s, ninja, cub).is_err(), "battlefield");
    let (s, cub) = commander_ninja_combat(|scenario, ninja| scenario.card_in_graveyard(P0, ninja));
    let ninja = s.player(P0).graveyard[0];
    assert!(commander_ninjutsu(&s, ninja, cub).is_err(), "graveyard");
    let (s, cub) =
        commander_ninja_combat(|scenario, ninja| scenario.card_in_command_zone(P1, ninja));
    assert!(
        commander_ninjutsu(&s, s.command[0], cub).is_err(),
        "an opponent's"
    );
    let (s, cub) =
        commander_ninja_combat(|scenario, _| scenario.card_in_command_zone(P0, test_ninja()));
    assert!(
        commander_ninjutsu(&s, s.command[0], cub).is_err(),
        "ninjutsu"
    );
}

/// Rules 702.49a / 602.2b / 118.7a: ninjutsu abilities as a class. A
/// creature card in hand granted ninjutsu by a static ability (Satoru
/// Umezawa's "{2}{U}{B}") activates it from there; "ninjutsu abilities you
/// activate cost {1} less" (Silver-Fur Master) reduces it; activating it is
/// "activating a ninjutsu ability" (Satoru's trigger, which resolves first).
#[test]
fn ninjutsu_abilities_as_a_class() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                BEAR_CUB,
                SATORU_UMEZAWA,
                SILVER_FUR_MASTER,
                ISLAND,
                SWAMP,
                PLAINS,
            ],
        )
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[OPT, SHOCK, PACIFISM])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, bears, "Ninjutsu");
    let lands: Vec<ObjectId> = [ISLAND, SWAMP, PLAINS]
        .iter()
        .map(|l| s.find_on_battlefield(P0, l).unwrap())
        .collect();
    // {2}{U}{B} less {1}: three lands pay it.
    let s = activate(
        &s,
        P0,
        bears,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(cub)],
            ..Payment::tap(&lands)
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the ability and Satoru's trigger");
    let s = resolve_top(&s);
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    // The other two go to the bottom in the order chosen.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected to order the rest: {:?}", s.pending);
    };
    let s = choose(&s, P0, cards);
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
}

/// Rule 702.142b: boast abilities as a class: "whenever you activate a
/// boast ability" triggers; "boast abilities you activate cost {1} less
/// for each [Dragon] you control"; "creatures you control can boast twice
/// during each of your turns rather than once" (602.5b).
#[test]
fn boast_abilities_as_a_class() {
    let boaster = CardDefinition::creature(
        OracleId::new("test-boaster-2"),
        "Boaster Two",
        "{R}",
        &["Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::boast(
            vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Boast — {2}: You gain 1 life."),
    );
    let patron = CardDefinition::enchantment(OracleId::new("test-boast-patron"), "Patron", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::KeywordAbility(ActivatedKeyword::Boast)),
            ),
            vec![],
            Effect::gain_life(10),
        ))
        .with_ability(Ability::Static(StaticAbility::KeywordAbilitiesCostLess {
            keyword: ActivatedKeyword::Boast,
            filter: ObjectFilter::permanent(),
            amount: 1,
            for_each: Some(ObjectFilter::permanent().subtype("Dragon").you_control()),
        }))
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::YourTurn,
            ability: Box::new(StaticAbility::KeywordAbilitiesMoreTimesEachTurn {
                keyword: ActivatedKeyword::Boast,
                filter: ObjectFilter::creature().you_control(),
                times: 2,
            }),
        }));
    let dragon = CardDefinition::creature(
        OracleId::new("test-dragonling"),
        "Dragonling",
        "{0}",
        &["Dragon"],
        1,
        1,
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, boaster)
        .permanent(P0, patron)
        .permanent(P0, dragon)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let boaster = s.find_on_battlefield_named(P0, "Boaster Two").unwrap();
    let s = attack(&s, P0, &[boaster], P1);
    // {2} less one per Dragon: {1}, twice this turn.
    let s = advance_until(
        &activate(&s, P0, boaster, 0, vec![], Payment::from_pool()).unwrap(),
        |s| s.stack.is_empty(),
    );
    assert_eq!(s.player(P0).life, 31, "the trigger and the ability");
    let s = advance_until(
        &activate(&s, P0, boaster, 0, vec![], Payment::from_pool()).expect("twice"),
        |s| s.stack.is_empty(),
    );
    assert_eq!(s.player(P0).life, 42);
    assert!(s.player(P0).mana_pool.total() == 0);
}

/// Rules 702.1 / 107.1: "the number of abilities from among flying, first
/// strike, ... found among creatures you control. (Count each ability only
/// once.)"
#[test]
fn keyword_abilities_found_among_creatures_count_once_each() {
    let flier = |name: &str, kws: &[Keyword]| {
        CardDefinition::creature(OracleId::new(name), name, "{1}", &["Bird"], 1, 1)
            .with_keywords(kws)
    };
    let s = Scenario::new()
        .permanent(P0, flier("A", &[Keyword::Flying, Keyword::Lifelink]))
        .permanent(P0, flier("B", &[Keyword::Flying]))
        .permanent(P1, flier("C", &[Keyword::Trample]))
        .build();
    let amount = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::KeywordsAmong(vec![Keyword::Flying, Keyword::Lifelink, Keyword::Trample]),
    };
    assert_eq!(s.evaluate_amount(&amount, P0, None), 2);
}

/// Rules 608.2h / 702.16a / 113.1b: "you gain protection from the color of
/// your choice until end of turn": the color is fixed as the spell
/// resolves, so it still protects the player once the spell has left the
/// stack (the chosen color is no longer the spell's).
#[test]
fn rule_702_16a_player_protection_from_the_chosen_color_lasts() {
    let shield = CardDefinition::instant(OracleId::new("test-shield"), "Shield", "{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::you_have(
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ))]),
        ]),
    );
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = Scenario::new()
        .card_in_hand(P0, shield)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Shield").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, red);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P0)], Payment::from_pool()).is_err(),
        "protection from red: a red spell can't target the player"
    );
}

/// Rule 702.94b: a card revealed with its miracle ability stays revealed
/// while its trigger is on the stack (players get priority meanwhile), and
/// stops being revealed once that ability has resolved with the card still
/// in hand.
#[test]
fn rule_702_94b_revealed_until_the_miracle_trigger_leaves_the_stack() {
    let s = option(&miracle_draw_step(&[WRATH_OF_GOD, FOREST]), P0, 1);
    let wrath = s.find_in_hand(P0, &WRATH_OF_GOD).unwrap();
    assert_eq!(s.priority, Some(P0));
    assert!(
        s.visible_to(wrath, P1),
        "revealed with the trigger on the stack"
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(s.visible_to(wrath, P1), "still revealed as priority passes");
    let s = act(&s, GameAction::pass(P1));
    // Declined as it resolves: it stays in hand, no longer revealed.
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &WRATH_OF_GOD) == Some(wrath));
    assert!(!s.visible_to(wrath, P1));
}

/// Rules 702.85a / 610.5: "whenever you cast a spell with cascade": one that
/// has it printed or given as it's cast, not one without.
#[test]
fn rule_702_85a_casting_a_spell_with_cascade() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_keyword_ability(KeywordAbility::Cascade, true),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let nexus = CardDefinition::enchantment(OracleId::new("test-nexus"), "Nexus", "{0}")
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().with_type(CardType::Artifact),
            ability: Box::new(Ability::cascade()),
        }));
    let printed = CardDefinition::enchantment(OracleId::new("test-printed"), "Printed", "{0}")
        .with_ability(Ability::cascade());
    let artifact = CardDefinition::artifact(OracleId::new("test-artifact"), "Artifact", "{0}");
    let plain = CardDefinition::enchantment(OracleId::new("test-plain"), "Plain", "{0}");
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, nexus)
        .card_in_hand(P0, printed)
        .card_in_hand(P0, artifact)
        .card_in_hand(P0, plain)
        .build();
    for (name, life) in [("Printed", 21), ("Artifact", 21), ("Plain", 20)] {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
        assert_eq!(resolve_stack(&s).player(P0).life, life, "{name}");
    }
}

/// Rules 702.174a / 702.174j: "gift an Octopus": the opponent it's promised
/// to creates an 8/8 blue Octopus.
#[test]
fn gift_an_octopus() {
    let spell = CardDefinition::instant(OracleId::new("test-octogift"), "Test Octogift", "{0}")
        .gift(Gift::Octopus)
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Test Octogift").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], gift_to(P1)).unwrap());
    let octopus = s.permanents_controlled_by(P1);
    assert_eq!(octopus.len(), 1);
    assert_eq!(pt(&s, octopus[0]), (8, 8));
    let c = s.characteristics(octopus[0]).unwrap();
    assert!(c.has_subtype("Octopus") && c.colors.contains(&Color::Blue));
}

/// Rules 118.9 / 702.29a: "you may pay {0} rather than pay the cycling cost
/// of the first card you cycle each turn": the first card, whether or not it
/// was cycled for {0} and whether or not the permanent was there; an X in
/// the cycling cost replaced is 0 (107.3).
#[test]
fn rule_118_9_an_alternative_cycling_cost_for_the_first_card_each_turn() {
    let nest = || {
        CardDefinition::enchantment(OracleId::new("test-nest"), "Test Nest", "{0}").with_ability(
            Ability::Static(
                StaticAbility::alternative_activation_cost(KeywordAbility::Cycling, "{0}")
                    .first_each_turn(),
            ),
        )
    };
    let s = Scenario::new()
        .permanent(P0, nest())
        .hand(P0, &[LONELY_SANDBAR, LONELY_SANDBAR])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cards: Vec<ObjectId> = s.player(P0).hand.iter().copied().take(2).collect();
    let i = ability_index(&s, cards[0], "cycling");
    let free = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let cycled = resolve_top(&activate(&s, P0, cards[0], i, vec![], free()).unwrap());
    assert!(
        activate(&cycled, P0, cards[1], i, vec![], free()).is_err(),
        "the second card this turn"
    );
    let s1 = resolve_top(&activate(&s, P0, cards[0], i, vec![], Payment::from_pool()).unwrap());
    assert!(
        activate(&s1, P0, cards[1], i, vec![], free()).is_err(),
        "the first was cycled, for its cost"
    );
    // Without the permanent as the first was cycled.
    let mut s2 = Scenario::new()
        .hand(P0, &[LONELY_SANDBAR, LONELY_SANDBAR])
        .card_in_hand(P0, nest())
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let cards = [s2.player(P0).hand[0], s2.player(P0).hand[1]];
    s2 = resolve_top(&activate(&s2, P0, cards[0], i, vec![], Payment::from_pool()).unwrap());
    let nest = s2.find_in_hand_named(P0, "Test Nest").unwrap();
    s2 = resolve_top(&cast_from(&s2, P0, nest, vec![], Payment::default()).unwrap());
    assert!(activate(&s2, P0, cards[1], i, vec![], free()).is_err());
}
