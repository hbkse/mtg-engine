//! Life totals (rule 119) and what damage can be dealt to (rule 120):
//! setting a life total (119.5, Blessed Wind) and damage to an object
//! that's not a creature, planeswalker or battle (120.1a), and excess
//! damage (120.10, Maarika, Brutal Gladiator; 120.4b, from a fight),
//! counting graveyards (404.1), and what was dealt damage "this way"
//! (120.3).

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::*;

fn blessed_wind(target: PlayerId, life: i32, extra: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .life(target, life)
        .mana(P0, ManaType::White, 9)
        .hand(P0, &[BLESSED_WIND])
        .battlefield(P1, extra)
        .build();
    let s = cast(
        &s,
        P0,
        &BLESSED_WIND,
        vec![Target::Player(target)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

#[test]
fn a_life_total_set_higher_is_life_gained() {
    // Rule 119.5: the player gains the difference.
    let s = blessed_wind(P1, 7, &[]);

    assert_eq!(s.player(P1).life, 20);
    let gained: i32 = s
        .history
        .this_turn
        .iter()
        .map(|e| match e {
            GameEvent::LifeGained {
                player: P1, amount, ..
            } => *amount,
            _ => 0,
        })
        .sum();
    assert_eq!(gained, 13);
}

#[test]
fn a_life_total_set_lower_is_life_lost() {
    let s = blessed_wind(P0, 35, &[]);

    assert_eq!(s.player(P0).life, 20);
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::LifeLost { player: P0, .. }))
    );
}

#[test]
fn a_life_total_cant_rise_if_players_cant_gain_life() {
    // Setting the total is gaining life, so "players can't gain life"
    // stops it.
    let s = blessed_wind(P1, 7, &[GIANT_CINDERMAW]);

    assert_eq!(s.player(P1).life, 7);
}

/// Rules 119.7 / 702.5d: "enchanted player can't gain life" stops that
/// player's life gain only.
#[test]
fn an_enchanted_player_cant_gain_life() {
    let wound = CardDefinition::aura_enchanting_player(
        OracleId::new("test-wound"),
        "Test Wound",
        "{B}",
        ControllerFilter::Any,
    )
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::EnchantedPlayer,
    )));
    let feast = CardDefinition::sorcery(OracleId::new("test-feast"), "Test Feast", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::EachPlayer,
            amount: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .card_in_hand(P0, wound)
        .card_in_hand(P0, feast)
        .build();
    let card = s.find_in_hand_named(P0, "Test Wound").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.cant_gain_life(P1) && !s.cant_gain_life(P0));
    let card = s.find_in_hand_named(P0, "Test Feast").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 20));
}

/// Rules 119.7 / 611.2a: "they can't gain life for the rest of the game"
/// outlasts the turn.
#[test]
fn a_player_cant_gain_life_for_the_rest_of_the_game() {
    let curse = CardDefinition::sorcery(OracleId::new("test-curse"), "Test Curse", "{0}").spell(
        vec![],
        Effect::ForAsLongAs {
            condition: ForAsLongAs::TheRestOfTheGame,
            effect: Box::new(Effect::player_gets(
                PlayerRef::EachOpponent,
                StaticAbility::cant_gain_life(Who::You),
            )),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, curse)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Curse").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.cant_gain_life(P1));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.cant_gain_life(P1), "after the turn ended");
    assert!(!s.cant_gain_life(P0));
}

#[test]
fn damage_isnt_dealt_to_a_noncreature_permanent() {
    // Rule 120.1a. An ad-hoc spell dealing damage to each permanent (no
    // real card says that; targets and "each creature" already exclude
    // other permanents).
    let blast = CardDefinition::instant(OracleId::new("blast-each-permanent"), "Blast", "{R}")
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::permanent()),
                amount: Amount::Fixed(2),
            },
        );
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .card_in_hand(P0, blast)
        .build();
    let card = s.player(P0).hand[0];
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();

    let s = resolve_top(&s);

    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::DamageDealt { object: Some(o), .. } if *o == forest)),
        "no damage was dealt to the land"
    );
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_none(),
        "the 2/2 died"
    );
}

fn maarika_attacks() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAARIKA_BRUTAL_GLADIATOR])
        .battlefield(P1, &[AEGIS_TURTLE, CHROMATIC_SPHERE])
        .build();
    let maarika = s
        .find_on_battlefield(P0, &MAARIKA_BRUTAL_GLADIATOR)
        .unwrap();
    let s = attack(&s, P0, &[maarika], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

#[test]
fn a_creature_that_must_be_blocked_is_blocked_if_able() {
    let s = maarika_attacks();

    let err = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();

    assert!(matches!(err, InvalidAction::IllegalBlocker { .. }), "{err}");
}

#[test]
fn damage_beyond_lethal_is_excess_damage() {
    // Rule 120.10: 7 damage to a 0/5 is 2 excess, so Maarika's trigger
    // makes its controller sacrifice a noncreature, nonland permanent.
    let s = maarika_attacks();
    let maarika = s
        .find_on_battlefield(P0, &MAARIKA_BRUTAL_GLADIATOR)
        .unwrap();
    let turtle = s.find_on_battlefield(P1, &AEGIS_TURTLE).unwrap();
    let s = block(&s, P1, turtle, maarika);

    let s = advance_until(&s, |s| {
        s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_none() || s.pending.is_some()
    });
    let s = match &s.pending {
        Some(Decision::EffectChoice { .. }) => {
            let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
            choose(&s, P1, vec![sphere])
        }
        _ => s,
    };

    assert!(s.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_none());
    assert!(s.find_in_graveyard(P1, &AEGIS_TURTLE).is_some());
}

/// Rules 701.14a / 120.4a-b: "target creature you control fights target
/// creature an opponent controls. If the creature the opponent controls is
/// dealt excess damage this way, add that much {R}" (The Last Agni Kai):
/// the excess the second creature was dealt is "that much".
#[test]
fn excess_damage_dealt_by_a_fight() {
    let kai = CardDefinition::instant(OracleId::new("test-kai"), "Test Kai", "{0}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls(),
        ],
        Effect::seq(vec![
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            }
            .named("damaged"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::excess_named("damaged"),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_WURM])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, kai)
        .build();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Kai").unwrap();
    let power = s.power(wurm).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(wurm), Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.player(P0).life,
        20 + power - 2,
        "beyond the Bear's 2 toughness"
    );
}

/// Rules 120.4a / 702.2c: from a source with deathtouch, any nonzero
/// amount is lethal, so the rest is excess: a 2-power deathtouch creature
/// fighting a 3/3 deals it 1 excess ("add that much"), and the damage
/// event says it was excess (120.10, "is dealt excess damage" triggers).
#[test]
fn deathtouch_damage_beyond_one_is_excess() {
    let kai = CardDefinition::instant(OracleId::new("test-kai"), "Test Kai", "{0}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls(),
        ],
        Effect::seq(vec![
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            }
            .named("damaged"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::excess_named("damaged"),
            },
        ]),
    );
    let stinger = CardDefinition::creature(
        OracleId::new("test-stinger"),
        "Test Stinger",
        "{0}",
        &[],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch]);
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .object(ObjectFilter::creature().opponent_controls())
                        .with(EventPredicate::Excess),
                ),
                vec![],
                Effect::gain_life(10),
            )
            .with_text("test"),
        );
    let s = Scenario::new()
        .permanent(P0, stinger)
        .permanent(P0, watcher)
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, kai)
        .build();
    let stinger = s.find_on_battlefield_named(P0, "Test Stinger").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand_named(P0, "Test Kai").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(stinger), Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20 + 1 + 10, "1 excess, and the trigger");
}

/// Rules 120.1 / 120.4a / 603.2c: "two target creatures you control each
/// deal damage equal to their power to target creature": each is the
/// source of its own damage, equal to its own power, and they deal it at
/// the same time (one event: a "one or more" ability triggers once).
#[test]
fn several_sources_each_deal_damage_at_once() {
    let your_target = |i| ObjectFilter::creature().with(Predicate::IsTarget(i));
    let volley = CardDefinition::instant(OracleId::new("test-volley"), "Test Volley", "{0}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls().separate_word(),
        ],
        Effect::DealDamage {
            from: Objects::Matching(
                ObjectFilter::creature().any_of(vec![your_target(0), your_target(1)]),
            ),
            to: DamageTo::Target(2),
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    );
    let wall = CardDefinition::creature(OracleId::new("test-wall"), "Test Wall", "{0}", &[], 0, 20);
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::creature()),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SIEGE_WURM])
        .permanent(P0, watcher)
        .permanent(P1, wall)
        .card_in_hand(P0, volley)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let total = s.power(bear).unwrap() + s.power(wurm).unwrap();
    let card = s.find_in_hand_named(P0, "Test Volley").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![
                Target::Object(bear),
                Target::Object(wurm),
                Target::Object(wall),
            ],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(wall).unwrap().damage, total, "each its own power");
    assert_eq!(s.stack.len(), 1, "one damage event");
}

/// Rules 120.4d / 603.2c: "whenever this creature is dealt damage" triggers
/// once for the damage dealt to it at the same time, however many sources
/// dealt it, and "that much" is all of it (Screaming Nemesis's ruling).
#[test]
fn is_dealt_damage_triggers_once_for_damage_from_several_sources_at_once() {
    let your_target = |i| ObjectFilter::creature().with(Predicate::IsTarget(i));
    let volley = CardDefinition::instant(OracleId::new("test-volley"), "Test Volley", "{0}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls().separate_word(),
        ],
        Effect::DealDamage {
            from: Objects::Matching(
                ObjectFilter::creature().any_of(vec![your_target(0), your_target(1)]),
            ),
            to: DamageTo::Target(2),
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    );
    let wall = CardDefinition::creature(OracleId::new("test-wall"), "Test Wall", "{0}", &[], 0, 20)
        .with_ability(Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SIEGE_WURM])
        .permanent(P1, wall)
        .card_in_hand(P0, volley)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let total = s.power(bear).unwrap() + s.power(wurm).unwrap();
    let card = s.find_in_hand_named(P0, "Test Volley").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![
                Target::Object(bear),
                Target::Object(wurm),
                Target::Object(wall),
            ],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "one trigger for both sources");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20 + total, "that much: all of it");
}

/// Rule 603.2c: "whenever a creature is dealt damage" triggers once for
/// each creature dealt damage, even by one source at once.
#[test]
fn is_dealt_damage_triggers_for_each_recipient() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P1, &[SIEGE_WURM, SERRA_ANGEL])
        .hand(P0, &[PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 2);
}

/// Rules 120.4d / 603.2c: "whenever this deals 4 or more damage" counts
/// all the damage it deals at once, whatever the recipients: 2 to each of
/// two creatures triggers it once; 3 to one doesn't.
#[test]
fn deals_n_or_more_damage_counts_what_a_source_deals_at_once() {
    let brute =
        CardDefinition::creature(OracleId::new("test-brute"), "Test Brute", "{0}", &[], 1, 1)
            .with_ability(Ability::triggered(
                Trigger::deals_damage_at_least(ObjectFilter::attached_self(), 4),
                vec![],
                Effect::gain_life(1),
            ));
    let sweep = |id: &str, amount: i32, to: DamageTo| {
        CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(
            vec![],
            Effect::DealDamage {
                from: Objects::Matching(ObjectFilter::creature().named("Test Brute")),
                to,
                amount: Amount::Fixed(amount),
            },
        )
    };
    let s = Scenario::new()
        .permanent(P0, brute)
        .battlefield(P1, &[SIEGE_WURM, SERRA_ANGEL])
        .card_in_hand(
            P0,
            sweep(
                "two-each",
                2,
                DamageTo::Each(ObjectFilter::creature().opponent_controls()),
            ),
        )
        .card_in_hand(
            P0,
            sweep(
                "three-players",
                3,
                DamageTo::Players(PlayerRef::EachOpponent),
            ),
        )
        .build();
    let cast_it = |s: &GameState, id: &str| {
        let card = s.find_in_hand_named(P0, id).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let four = cast_it(&s, "two-each");
    assert_eq!(four.stack.len(), 1, "2 + 2 at once: once");
    let three = cast_it(&s, "three-players");
    assert!(three.stack.is_empty(), "3 isn't 4 or more");
}

/// Rule 404.1: "for each graveyard with seven or more cards in it" counts
/// the players whose graveyard qualifies (Master's Councillors).
#[test]
fn counting_graveyards_with_seven_or_more_cards() {
    let count = Amount::CountPlayers {
        players: PlayerRef::EachPlayer,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::card_in_graveyard().controlled_by_that_player(),
                ),
                what: Aggregate::Count,
            },
            n: 7,
        }),
    };
    let s = Scenario::new()
        .graveyard(P0, &[FOREST; 7])
        .graveyard(P1, &[FOREST; 6])
        .build();
    assert_eq!(s.evaluate_amount(&count, P0, None), 1);
    let s = Scenario::new()
        .graveyard(P0, &[FOREST; 8])
        .graveyard(P1, &[FOREST; 7])
        .build();
    assert_eq!(s.evaluate_amount(&count, P0, None), 2);
}

/// A "{0}: 1 damage to any target" ability (0) and "{0}: 1 damage to any
/// target; if a Dragon is dealt damage this way, destroy it" (1).
fn dragon_slayer() -> CardDefinition {
    let zero = || vec![Cost::Mana(ManaCost::parse("{0}").unwrap())];
    CardDefinition::artifact(OracleId::new("test-slayer"), "Slayer", "{0}")
        .with_ability(Ability::activated(
            zero(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        ))
        .with_ability(Ability::activated(
            zero(),
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(1, 0).named("damaged"),
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Dragon")
                        .among(Objects::named("damaged")),
                )),
            ]),
        ))
}

fn five_five(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", subtypes, 5, 5)
}

/// Activates the slayer's ability at `target` (P1's creature by name, or
/// P1) and resolves it.
fn slay(s: &GameState, ability: usize, target: Option<&str>) -> GameState {
    let slayer = s.find_on_battlefield_named(P0, "Slayer").unwrap();
    let target = match target {
        Some(name) => Target::Object(s.find_on_battlefield_named(P1, name).unwrap()),
        None => Target::Player(P1),
    };
    resolve_top(&activate(s, P0, slayer, ability, vec![target], Payment::default()).unwrap())
}

/// Rule 120.3: "if a Dragon is dealt damage this way": the permanent the
/// instruction dealt damage to, if it's a Dragon.
#[test]
fn a_dragon_dealt_damage_this_way() {
    let s = Scenario::new()
        .permanent(P0, dragon_slayer())
        .permanent(P1, five_five("Wyrm", &["Dragon"]))
        .permanent(P1, five_five("Giant", &["Giant"]))
        .build();
    let dragon = slay(&s, 1, Some("Wyrm"));
    assert!(dragon.find_on_battlefield_named(P1, "Wyrm").is_none());
    let giant = slay(&s, 1, Some("Giant"));
    let g = giant.find_on_battlefield_named(P1, "Giant").unwrap();
    assert_eq!(
        giant.object(g).unwrap().damage,
        1,
        "not a Dragon: only damaged"
    );
    // A player dealt damage: no permanent was, so no Dragon is destroyed.
    let player = slay(&s, 1, None);
    assert_eq!(player.player(P1).life, 19);
    assert!(player.find_on_battlefield_named(P1, "Wyrm").is_some());
}

/// Rules 120.3 / 615.6: damage that was prevented was never dealt, so the
/// Dragon wasn't dealt damage this way; nor was one the same source
/// damaged earlier in the turn.
#[test]
fn a_dragon_not_dealt_damage_this_way() {
    let shielded =
        five_five("Wyrm", &["Dragon"]).with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            from: None,
            to_player: None,
            amount: Default::default(),
        }));
    let s = Scenario::new()
        .permanent(P0, dragon_slayer())
        .permanent(P1, shielded)
        .build();
    let s = slay(&s, 1, Some("Wyrm"));
    assert!(
        s.find_on_battlefield_named(P1, "Wyrm").is_some(),
        "prevented"
    );

    let s = Scenario::new()
        .permanent(P0, dragon_slayer())
        .permanent(P1, five_five("Wyrm", &["Dragon"]))
        .build();
    let s = slay(&s, 0, Some("Wyrm"));
    let s = slay(&s, 1, None);
    let wyrm = s.find_on_battlefield_named(P1, "Wyrm").unwrap();
    assert_eq!(
        s.object(wyrm).unwrap().damage,
        1,
        "damaged earlier, not this way"
    );
}

/// "Each player gains 3 life."
fn test_feast() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-feast"), "Test Feast", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::EachPlayer,
            amount: Amount::Fixed(3),
        },
    )
}

/// Rule 614.1a: a life gain replaced by an effect: Tainted Remedy's
/// controller's opponent loses that much life instead of gaining it; its
/// controller gains normally.
#[test]
fn life_gain_replaced_by_losing_that_much() {
    let s = Scenario::new()
        .battlefield(P1, &[TAINTED_REMEDY])
        .card_in_hand(P0, test_feast())
        .build();
    let feast = s.find_in_hand_named(P0, "Test Feast").unwrap();
    let s = resolve_top(&cast_from(&s, P0, feast, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 23);
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::LifeGained { player: P0, .. })),
        "no life was gained"
    );
}

/// A test permanent with "{0}: [effect]", activated by its controller and
/// resolved.
fn with_ability(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    five_five(name, &["Beast"])
        .with_ability(Ability::activated(vec![], targets, effect).with_text("go"))
}

fn go(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield_named(player, name).unwrap();
    let index = ability_index(s, id, "go");
    resolve_top(&activate(s, player, id, index, targets, Payment::default()).unwrap())
}

/// Rules 702.15b / 702.15e / 119.9: a lifelink trampler dealing combat
/// damage to its blocker and the player at once causes one life gain
/// event: "whenever you gain life" triggers once (Wax-Wane Witness's
/// ruling), for all 5.
#[test]
fn a_lifelink_source_dealing_damage_at_once_gains_life_once() {
    let leech = CardDefinition::creature(OracleId::new("Leech"), "Leech", "{0}", &["Leech"], 5, 5)
        .with_keywords(&[Keyword::Lifelink, Keyword::Trample]);
    let watcher = CardDefinition::enchantment(OracleId::new("Watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::Sequence(vec![]),
        ));
    let s = Scenario::new()
        .permanent(P0, leech)
        .permanent(P0, watcher)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let leech = s.find_on_battlefield_named(P0, "Leech").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[leech], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, cub, leech);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 25);
    assert_eq!(s.stack.len(), 1, "one life gain event");
}

/// Rules 614.1a / 120.3a: "damage that would reduce your life total to less
/// than 1 reduces it to 1 instead": the damage is still dealt in full, so
/// its source's lifelink gains all of it.
#[test]
fn damage_can_reduce_a_life_total_only_to_the_floor() {
    let worship = CardDefinition::enchantment(OracleId::new("test-worship"), "Worship", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(Who::You, None, None),
            instead: Instead::ReducesLifeTotalTo(1),
        }));
    let leech = with_ability(
        "Leech",
        vec![TargetSpec::player()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(5),
        },
    )
    .with_keywords(&[Keyword::Lifelink]);
    let s = Scenario::new()
        .active_player(P1)
        .life(P0, 3)
        .permanent(P0, worship)
        .permanent(P1, leech)
        .build();
    let s = go(&s, P1, "Leech", vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 1);
    assert_eq!(s.player(P1).life, 25, "lifelink: all 5 damage was dealt");
}

/// Rules 120.3 / 608.2h: "you gain life equal to the damage dealt this
/// way" counts only the damage actually dealt (615.6: none that was
/// prevented).
#[test]
fn the_damage_dealt_this_way_is_after_prevention() {
    let syphon = with_ability(
        "Syphon",
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(2),
            }
            .named("damaged"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("damaged"),
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, syphon)
        .battlefield(P1, &[URZAS_ARMOR])
        .build();
    let s = go(&s, P0, "Syphon", vec![]);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 120.4d: "deals X damage to each creature with flying and each
/// player" is one instruction: the source dealt its damage once, to all of
/// them at the same time.
#[test]
fn one_instruction_deals_damage_to_creatures_and_players() {
    let hurricane = with_ability(
        "Hurricane",
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .permanent(P0, hurricane)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let first = s.history.this_turn.len();
    let s = go(&s, P0, "Hurricane", vec![]);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    let dealt = s.history.this_turn[first..]
        .iter()
        .filter(|e| matches!(e, GameEvent::SourceDealtDamage { amount: 3, .. }))
        .count();
    assert_eq!(dealt, 1, "one event for all 3 damage");
}

/// Rules 120.3 / 608.2h: "deals 4 damage to target creature and 2 damage
/// to that creature's controller" is one instruction with a different
/// amount for each: the source dealt its damage once, to both at the same
/// time, with the controller read before any damage is dealt.
#[test]
fn one_instruction_deals_different_amounts_at_once() {
    let outrage = with_ability(
        "Outrage",
        vec![TargetSpec::creature()],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(4)),
                (
                    DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    Amount::Fixed(2),
                ),
            ],
        ),
    );
    let s = Scenario::new()
        .permanent(P0, outrage)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let first = s.history.this_turn.len();
    let s = go(&s, P0, "Outrage", vec![Target::Object(bear)]);
    assert!(s.object(bear).is_none(), "the Bear Cub died");
    assert_eq!(s.player(P1).life, 18);
    let dealt = s.history.this_turn[first..]
        .iter()
        .filter(|e| matches!(e, GameEvent::SourceDealtDamage { .. }))
        .collect::<Vec<_>>();
    assert!(
        matches!(dealt[..], [GameEvent::SourceDealtDamage { amount: 6, .. }]),
        "one event for all 6 damage: {dealt:?}"
    );
}

/// Rules 119.3 / 119.9: "you and that player each gain that much life"
/// when that player is you: twice that much as one life-gaining event
/// (Angel of Destiny's ruling), so "whenever you gain life" triggers once;
/// two different players each gain it.
#[test]
fn you_and_that_player_each_gain_life_as_one_event_each() {
    let gift = with_ability(
        "Gift",
        vec![TargetSpec::player()],
        Effect::GainLifeEach {
            players: vec![PlayerRef::Controller, PlayerRef::Target(0)],
            amount: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .permanent(P0, gift)
        .battlefield(P0, &[AJANIS_PRIDEMATE])
        .build();
    let me = go(&s, P0, "Gift", vec![Target::Player(P0)]);
    assert_eq!(me.player(P0).life, 26);
    assert_eq!(me.stack.len(), 1, "Ajani's Pridemate triggers once");
    let both = go(&s, P0, "Gift", vec![Target::Player(P1)]);
    assert_eq!((both.player(P0).life, both.player(P1).life), (23, 23));
}

/// Rule 614.1a: "if a source you control would deal damage to a permanent
/// or player, it deals triple that damage instead".
#[test]
fn triple_damage() {
    let emancipation =
        CardDefinition::enchantment(OracleId::new("test-triple"), "Emancipation", "{0}")
            .with_ability(Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::DamageDealt {
                    source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    opponents_only: false,
                    to_player: None,
                    combat: None,
                    to: None,
                },
                instead: Instead::Triple,
            }));
    let s = Scenario::new()
        .permanent(P0, emancipation)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 11);
}

/// Rule 614.1a: "if a red source you control would deal an amount of
/// noncombat damage less than [this creature's] power to an opponent, that
/// source deals damage equal to [its] power instead": raised only when
/// less, only to an opponent (not their creatures), only noncombat, only
/// from red sources you control.
#[test]
fn damage_raised_to_a_minimum() {
    let raiser = CardDefinition::creature(
        OracleId::new("test-raiser"),
        "Raiser",
        "{0}",
        &["God"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any)
                .color(Color::Red)
                .you_control(),
            opponents_only: false,
            to: None,
            to_player: Some(Who::Opponent),
            combat: Some(false),
        },
        instead: Instead::RaiseTo(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }),
    }));
    let bolt = |target: Target, caster: PlayerId| {
        let s = Scenario::new()
            .permanent(P0, raiser.clone())
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(caster, &[LIGHTNING_BOLT, LAVA_AXE])
            .mana(caster, ManaType::Red, 5)
            .active_player(caster)
            .build();
        let target = match target {
            Target::Object(_) => Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap()),
            t => t,
        };
        (s, target)
    };
    let (s, to) = bolt(Target::Player(P1), P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![to],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16, "3 raised to 4");
    let (s, to) = bolt(Target::Player(P1), P0);
    let s = resolve_top(&cast(&s, P0, &LAVA_AXE, vec![to], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 15, "5 isn't less than 4");
    let (s, to) = bolt(Target::Object(ObjectId(0)), P0);
    let id = match to {
        Target::Object(id) => id,
        _ => unreachable!(),
    };
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![to], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(
        s.history.this_turn.iter().any(|e| matches!(
            e,
            GameEvent::DamageDealt { object: Some(o), amount: 3, .. } if *o == id
        )),
        "a creature is no opponent"
    );
    let (s, to) = bolt(Target::Player(P0), P1);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![to],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17, "not a source you control");
}

/// Rule 615.12: "The damage can't be prevented" for one spell's damage:
/// prevention effects prevent none of it, but still prevent other damage.
#[test]
fn one_spells_damage_cant_be_prevented() {
    let combust = CardDefinition::instant(OracleId::new("test-combust"), "Combust", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage_by_cant_be_prevented(Objects::This),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(5),
            },
        ]),
    );
    let shielded = |name: &str| {
        five_five(name, &["Wall"]).with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: Default::default(),
        }))
    };
    let s = Scenario::new()
        .card_in_hand(P0, combust)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .permanent(P1, shielded("Wall A"))
        .permanent(P1, shielded("Wall B"))
        .build();
    let a = s.find_on_battlefield_named(P1, "Wall A").unwrap();
    let b = s.find_on_battlefield_named(P1, "Wall B").unwrap();
    let combust = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Combust")
        .unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, combust)
            .targets(vec![Target::Object(a)])
            .build(),
    ));
    assert!(
        s.find_on_battlefield_named(P1, "Wall A").is_none(),
        "5 damage dealt"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(b).unwrap().damage, 0, "the Bolt's is prevented");
}

/// Rules 120.3 / 603.10a: "Whenever a source you control deals noncombat
/// damage to a creature equal to that creature's toughness, draw a card."
/// Exactly its toughness: not more, not less.
#[test]
fn damage_equal_to_the_creatures_toughness() {
    let watcher = CardDefinition::enchantment(OracleId::new("Sharpshooter"), "Sharpshooter", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::in_zone(FilterZone::Any).you_control())
                    .object(ObjectFilter::creature())
                    .with(EventPredicate::Combat(false))
                    .with(EventPredicate::AmountEqualsToughness),
            ),
            vec![],
            Effect::draw(1),
        ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let hand = s.player(P0).hand.len();
    let hit = |card: &OracleId, t: ObjectId| {
        let s = cast(&s, P0, card, vec![Target::Object(t)], Payment::from_pool());
        advance_until(&s, |s| s.stack.is_empty())
            .player(P0)
            .hand
            .len()
    };
    assert_eq!(hit(&SHOCK, bears), hand, "2 damage to a 2/2: drew one");
    assert_eq!(hit(&LIGHTNING_BOLT, giant), hand, "3 to a 3/3");
    assert_eq!(hit(&LIGHTNING_BOLT, bears), hand - 1, "3 to a 2/2: none");
    assert_eq!(hit(&SHOCK, giant), hand - 1, "2 to a 3/3: none");
}

/// "If you would pay life while your library has at least that many cards
/// in it, exile that many cards from the top of your library instead."
fn life_payment_replacer() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("Replacer"), "Replacer", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LifePaid {
                who: Who::You,
                condition: Some(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::Aggregate {
                            over: Objects::Matching(ObjectFilter::card_in_library().you_own()),
                            what: Aggregate::Count,
                        }),
                        Box::new(Amount::EventAmount),
                    ),
                    n: 0,
                }),
            },
            instead: Instead::Effect(Box::new(Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::EventAmount),
            }))),
        }),
    )
}

/// Rules 119.4 / 614.1a: paying life is one event a replacement can
/// replace whole (no life is lost); one whose condition doesn't hold for
/// that much life leaves the payment alone; whether the life can be paid
/// at all is still judged by the life total (119.4).
#[test]
fn a_life_payment_replacement_replaces_the_whole_payment() {
    let position = |library: usize, life: i32| {
        Scenario::new()
            .permanent(P0, life_payment_replacer())
            .battlefield(P0, &[GREED])
            .unknown_library(P0, library)
            .life(P0, life)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let greed_draw = |s: &GameState| {
        let greed = s.find_on_battlefield(P0, &GREED).unwrap();
        let index = ability_index(s, greed, "Draw a card");
        activate(s, P0, greed, index, vec![], Payment::from_pool())
    };
    // Five cards: two exiled from the top instead, no life paid, then the
    // draw.
    let s = position(5, 20);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&greed_draw(&s).unwrap());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    // One card: fewer than 2, so the life is paid.
    let s = position(1, 20);
    let s = resolve_top(&greed_draw(&s).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.exile.is_empty());
    // 1 life: 2 life can't be paid, replacement or not.
    let s = position(5, 1);
    assert!(greed_draw(&s).is_err());
}

/// Rules 614.1a / 119.3 / 119.4 / 120.3a: "if your life total would be
/// reduced to 0 or less, instead your life total becomes 3": life lost to
/// an effect, from damage or paid that would leave it at 0 or less is
/// replaced (none is lost); a loss that leaves it above 0 isn't.
#[test]
fn a_replacement_for_life_reduced_to_zero_or_less() {
    let ward = CardDefinition::enchantment(OracleId::new("Last Stand"), "Last Stand", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LifeReducedToZeroOrLess { who: Who::You },
            instead: Instead::Effect(Box::new(Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            })),
        }));
    let drain = |n: i32| {
        with_ability(
            "Drainer",
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(n),
            },
        )
    };
    let shock = with_ability(
        "Shocker",
        vec![TargetSpec::player()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(7),
        },
    );
    let position = |life: i32, n: i32| {
        Scenario::new()
            .permanent(P1, ward.clone())
            .permanent(P0, drain(n))
            .permanent(P0, shock.clone())
            .life(P1, life)
            .build()
    };
    let s = go(&position(5, 5), P0, "Drainer", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 3, "to exactly 0: replaced");
    assert!(
        !s.history.this_turn.iter().any(|e| matches!(
            e,
            GameEvent::LifeLost { player, amount: 5, .. } if *player == P1
        )),
        "the 5 isn't lost (becoming 3 from 5 loses 2, 119.5)"
    );
    let s = go(&position(5, 4), P0, "Drainer", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 1, "above 0: lost as usual");
    let s = go(&position(5, 1), P0, "Shocker", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 3, "damage too");
}

/// "If an opponent would lose life during your turn, they lose twice that
/// much life instead."
fn life_loss_doubler() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("Doubler"), "Doubler", "{0}").with_ability(
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::Replace {
                event: ProposedEvent::life_lost(Who::Opponent),
                instead: Instead::Double,
            },
        ),
    )
}

/// Rules 614.1a / 119.3 / 120.3a: a life-loss replacement applies to life
/// lost to an effect and to life lost from damage; the damage itself is
/// unchanged (its lifelink gains only that much: Bloodletter of Aclazotz's
/// ruling); it applies only to the players it names, and only while its
/// condition holds.
#[test]
fn a_life_loss_replacement_doubles_life_lost_but_not_damage() {
    let drain = with_ability(
        "Drainer",
        vec![TargetSpec::player()],
        Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(2),
        },
    );
    let leech = with_ability(
        "Leech",
        vec![TargetSpec::player()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(3),
        },
    )
    .with_keywords(&[Keyword::Lifelink]);
    let position = || {
        Scenario::new()
            .permanent(P0, life_loss_doubler())
            .permanent(P0, drain.clone())
            .permanent(P0, leech.clone())
            .build()
    };
    let s = go(&position(), P0, "Drainer", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 16, "2 doubled");
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::LifeLost {
            player: P1,
            amount: 4,
            ..
        }
    )));
    let s = go(&position(), P0, "Drainer", vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 18, "you aren't an opponent");

    let s = go(&position(), P0, "Leech", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 14, "3 damage: 6 life lost");
    assert_eq!(s.player(P0).life, 23, "lifelink: the 3 damage dealt");

    // On the opponent's turn it doesn't apply.
    let theirs = Scenario::new()
        .permanent(P0, life_loss_doubler())
        .permanent(P1, drain.clone())
        .active_player(P1)
        .build();
    let s = go(&theirs, P1, "Drainer", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 18);
}

/// A Sliver with "When this creature dies, it deals 2 damage to each
/// opponent."
fn dying_sliver() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-sliver"),
        "Sparking Sliver",
        "{0}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: Amount::Fixed(2),
        })
        .with_text("When this creature dies, it deals 2 damage to each opponent."),
    )
}

/// Rules 113.7a / 603.10a / 608.2h: a dies trigger's "it deals damage" is
/// dealt by the permanent as it last existed on the battlefield, not by the
/// card it became: it had lifelink there (Syphon Sliver), so its controller
/// gains the life although the card in the graveyard has none.
#[test]
fn a_dead_permanent_deals_its_damage_as_it_last_existed() {
    let s = Scenario::new()
        .battlefield(P0, &[SYPHON_SLIVER])
        .permanent(P0, dying_sliver())
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sliver = s.find_on_battlefield_named(P0, "Sparking Sliver").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(sliver)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Sparking Sliver").is_none());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22, "lifelink as it last existed");
}

fn no_life_payments() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-no-life"), "No Life", "{0}").with_ability(
        Ability::Static(StaticAbility::players_cant_pay_for_costs(true, None, false)),
    )
}

/// Rule 119.4b: "players can't pay life to cast spells or to activate
/// abilities that aren't mana abilities": a Phyrexian symbol can't be paid
/// with life (mana still works), a non-mana ability's life cost can't be
/// paid, but a mana ability's can.
#[test]
fn players_cant_pay_life_for_spells_or_non_mana_abilities() {
    let spell = CardDefinition::sorcery(OracleId::new("test-phyrexian"), "Phyrexian", "{W/P}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, no_life_payments())
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Phyrexian").unwrap();
    let with_life = Payment {
        phyrexian_life: 1,
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, card, vec![], with_life).is_err());
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());

    let gadget = CardDefinition::artifact(OracleId::new("test-life-gadget"), "Life Gadget", "{0}")
        .with_ability(
            Ability::activated(vec![Cost::PayLife(1)], vec![], Effect::draw(1))
                .with_text("Pay 1 life: Draw a card."),
        )
        .with_ability(Ability::mana_ability(
            vec![Cost::PayLife(1)],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                restriction: None,
                rider: None,
                persistent: false,
            },
        ));
    let s = Scenario::new()
        .permanent(P0, no_life_payments())
        .permanent(P0, gadget)
        .unknown_library(P0, 2)
        .build();
    let gadget = s.find_on_battlefield_named(P0, "Life Gadget").unwrap();
    assert!(activate(&s, P0, gadget, 0, vec![], Payment::from_pool()).is_err());
    let s = activate(&s, P0, gadget, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).life, 19, "a mana ability's life is paid");
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Rules 120.10 / 603.2: "whenever a creature an opponent controls is dealt
/// excess noncombat damage, this deals damage equal to the excess to any
/// target other than that permanent": the excess is the event's (3 damage to a
/// 2/2 is 1 excess), and the permanent dealt it can't be the target.
#[test]
fn damage_equal_to_the_excess_in_the_triggering_event() {
    let fury = CardDefinition::enchantment(OracleId::new("test-fury"), "Fury", "{0}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .object(ObjectFilter::creature().opponent_controls())
                    .with(EventPredicate::Combat(false))
                    .with(EventPredicate::Excess),
            ),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventExcessDamage,
            },
        ),
    );
    let s = Scenario::new()
        .permanent(P0, fury)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.pending.is_some() || s.stack.is_empty());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19, "1 excess");
}

/// Rules 101.2 / 118.3 / 119.4b: "players can't pay life or sacrifice
/// nonland permanents to cast spells or activate abilities" (mana
/// abilities included): no life, no nonland permanent sacrificed; a land
/// may still be sacrificed, and paying 0 life still works.
#[test]
fn players_cant_pay_life_or_sacrifice_nonland_permanents_for_costs() {
    let ban = CardDefinition::artifact(OracleId::new("test-no-costs"), "No Costs", "{0}")
        .with_ability(Ability::Static(StaticAbility::players_cant_pay_for_costs(
            true,
            Some(ObjectFilter::permanent().not_type(CardType::Land)),
            true,
        )));
    let colorless = || Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
        restriction: None,
        rider: None,
        persistent: false,
    };
    let gadget = CardDefinition::artifact(OracleId::new("test-life-gadget"), "Life Gadget", "{0}")
        .with_ability(Ability::mana_ability(vec![Cost::PayLife(1)], colorless()))
        .with_ability(
            Ability::activated(vec![Cost::PayLife(0)], vec![], Effect::draw(1))
                .with_text("Pay 0 life: Draw a card."),
        );
    let treasure = CardDefinition::artifact(OracleId::new("test-treasure"), "Test Treasure", "{0}")
        .with_ability(Ability::mana_ability(
            vec![Cost::SacrificeThis],
            colorless(),
        ));
    let fodder = CardDefinition::artifact(OracleId::new("test-fodder"), "Test Fodder", "{0}")
        .with_ability(
            Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::draw(1))
                .with_text("Sacrifice this: Draw a card."),
        );
    let field = CardDefinition::land(OracleId::new("test-field"), "Test Field").with_ability(
        Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::draw(1))
            .with_text("Sacrifice this: Draw a card."),
    );
    let s = Scenario::new()
        .permanent(P0, ban)
        .permanent(P0, gadget)
        .permanent(P0, treasure)
        .permanent(P0, fodder)
        .permanent(P0, field)
        .unknown_library(P0, 3)
        .build();
    let id = |n: &str| s.find_on_battlefield_named(P0, n).unwrap();
    assert!(activate(&s, P0, id("Life Gadget"), 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, id("Life Gadget"), 1, vec![], Payment::from_pool()).is_ok());
    assert!(activate(&s, P0, id("Test Treasure"), 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, id("Test Fodder"), 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, id("Test Field"), 0, vec![], Payment::from_pool()).is_ok());
}

/// Rules 120.4a / 120.10: "deals 5 damage to target creature. Excess
/// damage is dealt to that creature's controller instead": the creature is
/// dealt only lethal damage (counting damage already marked) and the rest
/// is dealt to its controller, in the same damage event.
#[test]
fn excess_damage_dealt_to_another_recipient_instead() {
    let storm = CardDefinition::sorcery(OracleId::new("test-storm"), "Test Storm", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::damage_with_excess_to(5, 0, PlayerRef::ControllerOfTarget(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, storm)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    s.object_mut(bears).unwrap().damage = 1;
    let card = s.find_in_hand_named(P0, "Test Storm").unwrap();
    let before = s.history.this_turn.len();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let dealt: Vec<(Option<ObjectId>, Option<PlayerId>, i32)> = s.history.this_turn[before..]
        .iter()
        .filter_map(|e| match e {
            GameEvent::DamageDealt {
                object,
                player,
                amount,
                ..
            } => Some((*object, *player, *amount)),
            _ => None,
        })
        .collect();
    assert_eq!(dealt, vec![(Some(bears), None, 1), (None, Some(P1), 4)]);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Rules 120.1 / 120.4a: "each creature deals damage to itself equal to
/// its power" (`DamageTo::Itself`): each is dealt only its own damage, all
/// at once.
#[test]
fn each_creature_deals_damage_to_itself() {
    let blaze = CardDefinition::sorcery(OracleId::new("test-blaze"), "Test Blaze", "{0}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::Matching(ObjectFilter::creature()),
            to: DamageTo::Itself,
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, blaze)
        .build();
    let card = s.find_in_hand_named(P0, "Test Blaze").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    // Bears (2/2) dealt 2: dies; Hill Giant (3/3) dealt 3: dies.
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 120.3 / 120.4a / 603.2c: "each creature deals 1 damage to its
/// controller" (`DamageTo::ItsController`): every creature deals its own
/// damage to the player controlling it, all at the same time, so a player
/// is dealt damage once, by several sources (one `DamageDealt` for each).
#[test]
fn each_creature_deals_damage_to_its_controller() {
    let charm = CardDefinition::instant(OracleId::new("test-charm"), "Test Charm", "{0}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::Matching(ObjectFilter::creature()),
            to: DamageTo::ItsController,
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, charm)
        .build();
    let card = s.find_in_hand_named(P0, "Test Charm").unwrap();
    let before = s.history.this_turn.len();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 19);
    let events = &s.history.this_turn[before..];
    let dealt_to = |p: PlayerId| {
        events
            .iter()
            .filter(|e| matches!(e, GameEvent::DamageDealt { player: Some(x), .. } if *x == p))
            .count()
    };
    assert_eq!((dealt_to(P0), dealt_to(P1)), (2, 1), "one for each source");
    let at_once: Vec<(PlayerId, i32)> = events
        .iter()
        .filter_map(|e| match e {
            GameEvent::RecipientDealtDamage {
                player: Some(p),
                amount,
                ..
            } => Some((*p, *amount)),
            _ => None,
        })
        .collect();
    assert_eq!(
        at_once,
        vec![(P0, 2), (P1, 1)],
        "each player dealt damage once"
    );
    // No creature was dealt damage.
    assert_eq!(s.permanents().map(|o| o.damage).sum::<i32>(), 0);
}

/// Rules 119.4 / 603.2: "whenever you pay life, ... that many": paying life
/// (a cost) triggers it with that amount; losing life another way doesn't.
#[test]
fn rule_119_4_whenever_you_pay_life() {
    let font = || {
        CardDefinition::enchantment(OracleId::new("test-font"), "Test Font", "{0}").with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::LifeLost)
                        .by(Who::You)
                        .with(EventPredicate::LifePaid),
                ),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever you pay life, gain that much life."),
        )
    };
    let payer = CardDefinition::artifact(OracleId::new("test-payer"), "Test Payer", "{0}")
        .with_ability(
            Ability::activated(vec![Cost::PayLife(3)], vec![], Effect::draw(0))
                .with_text("Pay 3 life: Draw no cards."),
        );
    let s = Scenario::new()
        .permanent(P0, font())
        .permanent(P0, payer)
        .build();
    let payer = s.find_on_battlefield_named(P0, "Test Payer").unwrap();
    let s = activate(&s, P0, payer, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.stack.len(), 2, "the payment triggers the font");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "that much");
    // Losing life to an effect isn't paying it.
    let drain = CardDefinition::instant(OracleId::new("test-drain"), "Test Drain", "{0}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .permanent(P0, font())
        .card_in_hand(P0, drain)
        .build();
    let card = s.find_in_hand_named(P0, "Test Drain").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.stack.is_empty(), "no trigger");
}

/// Rules 119.9 / 120.3f / 702.15b: "whenever a white instant or sorcery
/// spell causes you to gain life": a white instant's own gain and its
/// lifelink damage trigger it; a green instant's gain doesn't, nor a white
/// creature's triggered ability.
#[test]
fn rule_119_9_what_caused_a_life_gain() {
    let watcher = || {
        CardDefinition::enchantment(OracleId::new("test-sunspeaker"), "Test Sunspeaker", "{0}")
            .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::LifeGained).by(Who::You).source(
                        ObjectFilter::spell()
                            .any_type(&[CardType::Instant, CardType::Sorcery])
                            .color(Color::White),
                    ),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "Whenever a white instant or sorcery spell causes you to gain life, draw a card.",
            ),
        )
    };
    let instant = |id: &str, mana: &str, effect: Effect, targets: Vec<TargetSpec>| {
        CardDefinition::instant(OracleId::new(id), id, mana).spell(targets, effect)
    };
    let white_gain = instant("Test White Gain", "{W}", Effect::gain_life(2), vec![]);
    let green_gain = instant("Test Green Gain", "{G}", Effect::gain_life(2), vec![]);
    let white_bolt = instant(
        "Test White Bolt",
        "{W}",
        Effect::damage(2, 0),
        vec![TargetSpec::any_target()],
    )
    .with_keywords(&[Keyword::Lifelink]);
    let cleric = CardDefinition::creature(
        OracleId::new("test-cleric"),
        "Test Cleric",
        "{W}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(1)).with_text("When this enters, you gain 1 life."),
    );
    let triggers_on = |card: CardDefinition, mana: ManaType, targets: Vec<Target>| {
        let name = card.name.clone();
        let s = Scenario::new()
            .permanent(P0, watcher())
            .card_in_hand(P0, card)
            .mana(P0, mana, 1)
            .unknown_library(P0, 5)
            .build();
        let id = s.find_in_hand_named(P0, &name).unwrap();
        let s = cast_from(&s, P0, id, targets, Payment::from_pool()).unwrap();
        let mut s = resolve_top(&s);
        // A creature's enters trigger resolves too.
        while s.stack.iter().any(|e| {
            e.source_object() != ObjectId::NONE
                && s.object(e.source_object())
                    .is_some_and(|o| o.card.name == name)
        }) {
            s = resolve_top(&s);
        }
        assert!(s.player(P0).life > 20, "{name} gained life");
        s.stack.len()
    };
    assert_eq!(
        triggers_on(white_gain, ManaType::White, vec![]),
        1,
        "a white instant"
    );
    assert_eq!(
        triggers_on(green_gain, ManaType::Green, vec![]),
        0,
        "a green instant"
    );
    assert_eq!(
        triggers_on(white_bolt, ManaType::White, vec![Target::Player(P1)]),
        1,
        "a white instant's lifelink damage"
    );
    assert_eq!(
        triggers_on(cleric, ManaType::White, vec![]),
        0,
        "a white creature's ability"
    );
}

/// Rules 608.2d / 120.1: "deals 1 damage to that player or a planeswalker
/// that player controls" (Curse of the Pierced Heart): no target; the
/// controller chooses the recipient as it resolves, with no choice when
/// that player controls no planeswalker.
#[test]
fn rule_120_1_damage_to_that_player_or_a_planeswalker_they_control() {
    let ping = CardDefinition::sorcery(OracleId::new("test-ping"), "Ping", "{0}").spell(
        vec![],
        Effect::DealDamageToPlayerOrPlaneswalker {
            from: Objects::This,
            player: PlayerRef::EachOpponent,
            amount: Amount::Fixed(1),
        },
    );
    let cast_ping = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &OracleId::new("test-ping"),
            vec![],
            Payment::default(),
        ))
    };
    // No planeswalker: the player, no choice.
    let s = Scenario::new().card_in_hand(P0, ping.clone()).build();
    let s = cast_ping(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 19);
    // A planeswalker: P0 chooses.
    let s = Scenario::new()
        .card_in_hand(P0, ping.clone())
        .card_in_hand(P0, ping)
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let loyalty = |s: &GameState| s.object(ajani).unwrap().counters[&CounterKind::Loyalty];
    let before = loyalty(&s);
    let s = cast_ping(&s);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::DamageRecipient { planeswalkers, .. },
            ..
        }) if planeswalkers == &vec![ajani]
    ));
    let s = option(&s, P0, 1);
    assert_eq!(loyalty(&s), before - 1);
    assert_eq!(s.player(P1).life, 20);
    let s = cast_ping(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(loyalty(&s), before - 1);
}

/// Rules 119.4 / 107.1c / 608.2c: "starting with you, each player may pay
/// any amount of life. Repeat this process until no one pays life. Each
/// player creates a 1/1 black Rat creature token for each 1 life they paid
/// this way" (Plague of Vermin): each player picks an amount up to their
/// life total or declines; the rounds go on while anyone pays
/// (`Window::ThisProcess`), and the tokens count every round's payments
/// (`Window::ThisResolution`).
#[test]
fn rule_119_4_paying_any_amount_of_life_until_no_one_pays() {
    let s = Scenario::new()
        .life(P0, 5)
        .life(P1, 3)
        .hand(P0, &[PLAGUE_OF_VERMIN])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLAGUE_OF_VERMIN,
        vec![],
        Payment::from_pool(),
    ));
    let options = |s: &GameState, who: PlayerId| match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseCost { options, .. },
            ..
        }) if *player == who => options.len(),
        other => panic!("{who:?} to pay any amount of life: {other:?}"),
    };
    let pay = |s: &GameState, who, n: usize| {
        assert_eq!(
            options(s, who),
            s.player(who).life as usize,
            "up to their life"
        );
        option(s, who, n - 1)
    };
    let decline = |s: &GameState, who| option(s, who, options(s, who));
    // Round one: 2 and 1. Round two: P1 pays 1 more. Round three: nobody.
    let s = pay(&s, P0, 2);
    let s = pay(&s, P1, 1);
    let s = decline(&s, P0);
    let s = pay(&s, P1, 1);
    let s = decline(&s, P0);
    let s = decline(&s, P1);
    assert!(s.pending.is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (3, 1));
    let rats = |p| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.is_token)
            .count()
    };
    assert_eq!((rats(P0), rats(P1)), (2, 2));
}

/// "If a spell or ability would cause its controller to gain life, that
/// player loses that much life instead."
fn test_gore() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-gore"), "Test Gore", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::Any).caused_by_own_spell_or_ability(),
            instead: Instead::Effect(Box::new(Effect::LoseLife {
                player: PlayerRef::ThatPlayer,
                amount: Amount::EventAmount,
            })),
        }),
    )
}

/// "Target player gains 3 life."
fn test_balm() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-balm"), "Test Balm", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::GainLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(3),
        },
    )
}

/// Rules 614.1a / 119.3: "if a spell or ability would cause its controller
/// to gain life, that player loses that much life instead": a player's own
/// spell gaining them life makes them lose it.
#[test]
fn rule_614_1a_life_gain_from_your_own_spell_replaced() {
    let s = Scenario::new()
        .permanent(P1, test_gore())
        .card_in_hand(P0, test_balm())
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-balm"),
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
}

/// Life gained from a spell another player controls isn't caused by a
/// spell its gainer controls: it's gained.
#[test]
fn rule_614_1a_life_gain_from_an_opponents_spell_isnt_replaced() {
    let s = Scenario::new()
        .permanent(P1, test_gore())
        .card_in_hand(P0, test_balm())
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-balm"),
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 23);
}

/// Rules 702.15b / 120.3f: life gained from lifelink damage is caused by
/// the damage, not by a spell or ability (Rain of Gore ruling): it's
/// gained.
#[test]
fn rule_702_15b_lifelink_isnt_a_spell_or_ability_gaining_life() {
    let bear = CardDefinition::creature(
        OracleId::new("test-lifelinker"),
        "Test Lifelinker",
        "{2}",
        &["Bear"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Lifelink]);
    let s = Scenario::new()
        .permanent(P1, test_gore())
        .permanent(P0, bear)
        .build();
    let bear = s.find_on_battlefield_named(P0, "Test Lifelinker").unwrap();
    let s = hit_unblocked(&s, bear);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 702.90b / 120.3b: "As long as your life total is 0 or less, all
/// damage is dealt to you as though its source had infect": damage to that
/// player is poison counters instead of life loss while the condition holds,
/// only to them (not to the opponent or a creature), and with 0 life they
/// don't lose (104.3b is replaced by "you don't lose the game for having 0
/// or less life").
#[test]
fn rule_702_90b_damage_dealt_to_you_as_though_its_source_had_infect() {
    let unlife = CardDefinition::enchantment(OracleId::new("test-unlife"), "Test Unlife", "{0}")
        .with_ability(Ability::Static(StaticAbility::NoLossForZeroLife))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 1,
            })),
            StaticAbility::DamageDealtAsThoughSourceHad {
                keyword: Keyword::Infect,
                from: None,
                to: Some(Who::You),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, unlife)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .life(P0, 3)
        .build();
    let bolt = |s: &GameState, who: PlayerId, at: PlayerId| {
        let card = s.find_in_hand(who, &LIGHTNING_BOLT).unwrap();
        let s = cast_from(s, who, card, vec![Target::Player(at)], Payment::from_pool()).unwrap();
        resolve_top(&s)
    };
    // 3 life: the damage is life loss.
    let s = bolt(&s, P0, P0);
    assert_eq!((s.player(P0).life, s.player(P0).poison()), (0, 0));
    assert_eq!(
        s.player(P0).status,
        PlayerStatus::InGame,
        "no loss for 0 life"
    );
    // 0 life: poison counters, not life loss.
    let s = bolt(&s, P0, P0);
    assert_eq!((s.player(P0).life, s.player(P0).poison()), (0, 3));
    // Damage the same source deals to the opponent is still life loss.
    let s = bolt(&s, P0, P1);
    assert_eq!((s.player(P1).life, s.player(P1).poison()), (17, 0));
}

/// "When this creature enters, if it's on the battlefield, it deals damage
/// equal to its power to target creature an opponent controls and that
/// creature deals damage equal to its power to this creature" (Stalking
/// Yeti), with the given power and toughness.
fn test_yeti(power: i32, toughness: i32) -> CardDefinition {
    let power_of = |what: Objects| Amount::Quantity {
        of: what,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        OracleId::new("test-yeti"),
        "Test Yeti",
        "{0}",
        &["Yeti"],
        power,
        toughness,
    )
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::Matches {
            what: Objects::Matching(ObjectFilter::attached_self()),
            filter: ObjectFilter::permanent(),
        },
        vec![TargetSpec::object(
            ObjectFilter::creature().opponent_controls(),
        )],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: power_of(Objects::This),
        }
        .and_deals(
            Objects::Target(0),
            DamageTo::Each(ObjectFilter::attached_self()),
            power_of(Objects::Target(0)),
        ),
    ))
}

/// "Whenever a creature fights, you gain 1 life."
fn fight_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-fight-watcher"), "Fight Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Fought)),
            vec![],
            Effect::gain_life(1),
        ))
}

/// Rules 120.3 / 120.4a / 608.2h: "it deals damage equal to its power to
/// target creature and that creature deals damage equal to its power to
/// this creature": two sources each dealing damage to the other in one
/// instruction, at the same time (both die, each having dealt its full
/// power), and not a fight (701.14: no fight triggers).
#[test]
fn rule_120_4a_two_sources_dealing_damage_to_each_other_at_once() {
    let s = Scenario::new()
        .card_in_hand(P0, test_yeti(3, 3))
        .permanent(P0, fight_watcher())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let yeti = s.find_in_hand_named(P0, "Test Yeti").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, yeti)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let yeti = s.find_on_battlefield_named(P0, "Test Yeti").unwrap();
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "3 damage"
    );
    assert_eq!(s.object(yeti).unwrap().damage, 2, "2 damage back");
    assert!(s.stack.is_empty(), "no fight trigger");
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 120.4a: dealt at the same time, so each deals damage equal to its
/// power even when the other's damage is lethal: both die.
#[test]
fn rule_120_4a_both_sources_die_from_each_others_damage() {
    let s = Scenario::new()
        .card_in_hand(P0, test_yeti(2, 2))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let yeti = s.find_in_hand_named(P0, "Test Yeti").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, yeti)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield_named(P0, "Test Yeti").is_none());
}

/// Aura Barbs: each enchantment is the source of the damage to its own
/// controller, then each Aura attached to a creature of the damage to that
/// creature (rules 120.1, 303.4).
#[test]
fn each_aura_deals_damage_to_what_its_attached_to() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GLORIOUS_ANTHEM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P0, &HILL_GIANT)
        .hand(P0, &[AURA_BARBS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &AURA_BARBS, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Rules 120.1 / 608.2h: "deals damage to each creature equal to that
/// creature's power" computes each creature's own amount and deals it all at
/// once.
#[test]
fn damage_to_each_creature_by_its_own_measure() {
    let mirror = CardDefinition::instant(OracleId::new("test-mirror"), "Mirror", "{0}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::Power,
            },
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_JUNK, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, mirror)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let wall = s.find_on_battlefield(P0, &WALL_OF_JUNK).unwrap();
    let spell = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
    assert!(s.object(angel).is_none(), "4 damage to a 4/4");
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.object(wall).unwrap().damage, 0);
}

/// Rules 120.1 / 700.1: "opponent previously dealt damage by it" looks back
/// over the whole game, however many turns ago it was.
#[test]
fn damage_a_player_was_dealt_is_remembered_all_game() {
    let hurt = Condition::Happened {
        event: EventFilter::new(EventKind::DamageDealt)
            .source(ObjectFilter::attached_self())
            .with(EventPredicate::PlayerIs(PlayerRef::EachOpponent)),
        window: Window::ThisGame,
    };
    let pinger = CardDefinition::artifact(OracleId::new("test-pinger"), "Pinger", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        ))
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::when(hurt, Effect::gain_life(5)),
        ));
    let s = Scenario::new()
        .permanent(P0, pinger)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    let ping = |p| {
        let at = vec![Target::Player(p)];
        resolve_top(&activate(&s, P0, pinger, 0, at, Payment::default()).unwrap())
    };
    for (whom, life) in [(P1, 25), (P0, 19)] {
        let s = advance_until(&ping(whom), |s| {
            s.turn.number == 5 && s.turn.step == Step::Upkeep
        });
        let s = resolve_top(&activate(&s, P0, pinger, 1, vec![], Payment::default()).unwrap());
        assert_eq!(s.player(P0).life, life);
    }
}

/// Rule 608.2c: "for each counter you put on a creature this way": each
/// creature's own number, kept by a delayed trigger.
#[test]
fn counters_put_this_way_are_known_creature_by_creature() {
    let bounty = CardDefinition::instant(OracleId::new("test-bounty"), "Bounty", "{0}").spell(
        vec![TargetSpec::creature().divided_among_at_most(3, 3)],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            }
            .named("put"),
            Effect::delayed(
                mtg_engine::state::DelayedAt::NextCleanup,
                Effect::RemoveCounters {
                    from: Objects::named("put"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            ),
        ]),
    );
    let mut s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .card_in_hand(P0, bounty)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    for id in [bear, angel] {
        s.object_mut(id)
            .unwrap()
            .counters
            .insert(CounterKind::PlusOnePlusOne, 3);
    }
    let spell = s.player(P0).hand[0];
    let at = [bear, bear, angel].map(Target::Object).to_vec();
    let s = resolve_top(&cast_from(&s, P0, spell, at, Payment::default()).unwrap());
    let powers = |s: &GameState| [bear, angel].map(|id| s.power(id).unwrap());
    assert_eq!(powers(&s), [2 + 5, 4 + 4]);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(powers(&s), [2 + 3, 4 + 3]);
}

/// Rule 614.9: "all damage that would be dealt to enchanted creature is
/// dealt to its controller instead": the creature's controller, not the
/// Aura's.
#[test]
fn damage_to_a_creature_is_dealt_to_its_controller_instead() {
    let link = CardDefinition::aura(
        OracleId::new("test-link"),
        "Test Link",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            to: Some(ObjectFilter::attached()),
            to_player: None,
            opponents_only: false,
            combat: None,
        },
        instead: Instead::RedirectToItsController,
    }));
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, link)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-link"),
        vec![Target::Object(bear)],
        Payment::default(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
}

/// Counts how often `trigger` triggers for P0: a permanent that draws no
/// attention but gains P0 100 life each time.
fn counts(trigger: Trigger) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-counts"), "Counts", "{0}")
        .with_ability(Ability::triggered(trigger, vec![], Effect::gain_life(100)))
}

/// Rules 120.4d / 120.9: "whenever a source you control deals damage, if at
/// least one permanent or player was dealt exactly 2 of that damage": once
/// for all the damage it deals at once, judged recipient by recipient, not
/// on the total.
#[test]
fn rule_120_9_exactly_so_much_damage_to_one_recipient() {
    let exactly = |player| {
        counts(Trigger::On(
            EventFilter::new(EventKind::SourceDealtDamage)
                .source(ObjectFilter::in_zone(FilterZone::Any).you_control())
                .with(EventPredicate::DealtExactly { amount: 2, player }),
        ))
    };
    let bolt = |to_creature: i32, to_player: i32| {
        with_ability(
            "Fork",
            vec![TargetSpec::creature()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(to_creature)),
                    (
                        DamageTo::Players(PlayerRef::EachOpponent),
                        Amount::Fixed(to_player),
                    ),
                ],
            ),
        )
    };
    let triggered = |watcher: CardDefinition, caster, to_creature, to_player| {
        let s = Scenario::new()
            .permanent(caster, bolt(to_creature, to_player))
            .permanent(P0, watcher)
            .permanent(P1, five_five("Wall", &["Wall"]))
            .active_player(caster)
            .build();
        let wall = s.find_on_battlefield_named(P1, "Wall").unwrap();
        go(&s, caster, "Fork", vec![Target::Object(wall)])
            .stack
            .len()
    };
    assert_eq!(triggered(exactly(None), P0, 1, 1), 0, "2 in all");
    assert_eq!(triggered(exactly(None), P0, 2, 1), 1);
    assert_eq!(triggered(exactly(None), P0, 3, 2), 1);
    assert_eq!(triggered(exactly(None), P0, 2, 2), 1, "once for both");
    assert_eq!(
        triggered(exactly(None), P1, 2, 2),
        0,
        "an opponent's source"
    );
    // "... deals exactly 2 damage to an opponent" is about the player alone.
    let opponent = || exactly(Some(Who::Opponent));
    assert_eq!(triggered(opponent(), P0, 2, 1), 0);
    assert_eq!(triggered(opponent(), P0, 1, 2), 1);
}

/// Rules 119.3 / 119.4 / 120.3a: "whenever a spell or ability you control
/// causes you to lose life" is about life its instructions have you lose,
/// not damage's life loss, life paid, or an opponent's spell's.
#[test]
fn rule_119_3_who_caused_a_loss_of_life() {
    let watcher = || {
        counts(Trigger::On(
            EventFilter::life_lost(Who::You).with(EventPredicate::CauseControlledBy(Who::You)),
        ))
    };
    let lose = |player| Effect::LoseLife {
        player,
        amount: Amount::Fixed(1),
    };
    let triggered = |caster: PlayerId, costs: Vec<Cost>, effect: Effect| {
        let source = five_five("Source", &["Beast"])
            .with_ability(Ability::activated(costs, vec![], effect).with_text("go"));
        let s = Scenario::new()
            .permanent(caster, source)
            .permanent(P0, watcher())
            .active_player(caster)
            .build();
        let s = go(&s, caster, "Source", vec![]);
        assert!(s.player(P0).life < 20, "P0 lost life");
        s.stack.len()
    };
    assert_eq!(triggered(P0, vec![], lose(PlayerRef::Controller)), 1);
    assert_eq!(triggered(P1, vec![], lose(PlayerRef::EachOpponent)), 0);
    assert_eq!(
        triggered(P0, vec![Cost::PayLife(1)], Effect::gain_life(0)),
        0,
        "paid"
    );
    let damage = Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(PlayerRef::Controller),
        amount: Amount::Fixed(1),
    };
    assert_eq!(triggered(P0, vec![], damage), 0, "damage");
    // Rule 119.5: a life total set lower is a loss it causes too.
    let set = Effect::SetLifeTotal {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(15),
    };
    assert_eq!(triggered(P0, vec![], set), 1);
}

/// Rule 120.4a: "if excess damage would be dealt, instead that damage is dealt
/// to its controller": how much that was is the instruction's excess, by its
/// name.
#[test]
fn excess_dealt_elsewhere_is_known_by_name() {
    let blast = CardDefinition::sorcery(OracleId::new("test-blast"), "Test Blast", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamageWithExcessTo {
                from: Objects::This,
                to: Objects::Target(0),
                amount: Amount::Fixed(4),
                excess_to: PlayerRef::ControllerOfTarget(0),
            }
            .named("damage"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::excess_named("damage"),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .card_in_hand(P0, blast)
        .build();
    let card = s.find_in_hand_named(P0, "Test Blast").unwrap();
    for (at, excess) in [(SERRA_ANGEL, 0), (BEAR_CUB, 2)] {
        let at = vec![Target::Object(bf(&s, P1, &at))];
        let s = resolve_top(&cast_from(&s, P0, card, at, Payment::default()).unwrap());
        assert_eq!(
            (s.player(P1).life, s.player(P0).life),
            (20 - excess, 20 + excess)
        );
    }
}

/// Rules 120.3a / 101.2: "damage doesn't cause you to lose life": the damage
/// is dealt (lifelink, triggers on it, no life lost), and life is lost and
/// paid as usual otherwise.
#[test]
fn damage_that_doesnt_cause_life_loss() {
    let shield = CardDefinition::enchantment(OracleId::new("test-shield"), "Test Shield", "{0}")
        .with_ability(Ability::Static(StaticAbility::damage_costs_no_life(
            Who::You,
        )))
        .with_ability(Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
        ));
    let biter = CardDefinition::creature(
        OracleId::new("test-biter"),
        "Test Biter",
        "{0}",
        &["Bat"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::draw(1),
    ));
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P0, shield)
        .permanent(P1, biter)
        .unknown_library(P1, 3)
        .build();
    let biter = s.find_on_battlefield_named(P1, "Test Biter").unwrap();
    let s = attack(&s, P1, &[biter], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 24));
    assert_eq!(s.stack.len(), 1, "it dealt combat damage");
    let s = resolve_top(&s);
    let s = act(&s, GameAction::pass(P1));
    let shield = s.find_on_battlefield_named(P0, "Test Shield").unwrap();
    let s = activate(&s, P0, shield, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).life, 18, "life can be paid");
    assert_eq!(resolve_top(&s).player(P0).life, 15, "and lost");
}

/// Rules 120.4 / 608.2h: "deals damage to each player equal to the number of
/// creatures that player controls": each player's amount is their own,
/// dealt at the same time.
#[test]
fn damage_to_each_player_is_counted_for_that_player() {
    let quake = CardDefinition::sorcery(OracleId::new("test-quake"), "Quake", "{0}").spell(
        vec![],
        Effect::damage_at_once(
            Objects::This,
            vec![(
                DamageTo::Players(PlayerRef::EachPlayer),
                Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::creature().controlled_by(ControllerFilter::ThatPlayer),
                    ),
                    what: Aggregate::Count,
                },
            )],
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .card_in_hand(P0, quake)
        .build();
    let quake = s.find_in_hand_named(P0, "Quake").unwrap();
    let s = resolve_top(&cast_from(&s, P0, quake, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
}

/// Rules 120.4b / 120.10: "if that creature was dealt excess damage this
/// turn, you gain X life, where X is that excess damage": the total over
/// the turn's damage events, only the excess.
#[test]
fn the_total_excess_damage_this_turn() {
    let dealt = || {
        EventFilter::new(EventKind::DamageDealt)
            .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature))
            .with(EventPredicate::Excess)
    };
    let tally = CardDefinition::instant(OracleId::new("test-tally"), "Test Tally", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::SumExcessDamage {
                event: dealt(),
                window: Window::ThisTurn,
            },
        },
    );
    let mut s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .card_in_hand(P0, tally)
        .build();
    for creature in [&GRIZZLY_BEARS, &SERRA_ANGEL, &BEAR_CUB] {
        let id = s.find_on_battlefield(P1, creature).unwrap();
        s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
    }
    let card = s.find_in_hand_named(P0, "Test Tally").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.player(P0).life,
        22,
        "one from each 2/2, none from the 4/4"
    );
}
