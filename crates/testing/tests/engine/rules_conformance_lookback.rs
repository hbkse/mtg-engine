//! Rules-conformance suite for looking back in time and last known
//! information (rules 603.10, 603.6, 603.4, 608.2b, 608.2h, 113.7a, 400.7,
//! and state-based actions as they meet leaves-the-battlefield triggers),
//! written from the Comprehensive Rules text: leaves-the-battlefield
//! abilities that existed only just before the event, values read from
//! objects that left, targets that became illegal or new objects, and
//! zone-change triggers looking for the object they moved. Behaviour
//! already tested elsewhere (`rules_look_back_triggers`,
//! `rules_triggered_abilities`, `rules_zones`, `rules_zone_change_events`,
//! `last_known_filters`) isn't repeated here.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine::*;

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-lookback-{name}"))
}

/// A vanilla creature costing {0}.
fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(id(name), name, "{0}", &["Beast"], power, toughness)
}

/// An enchantment: "`trigger`, you gain `n` life."
fn watcher(name: &str, trigger: Trigger, n: i32) -> CardDefinition {
    CardDefinition::enchantment(id(name), name, "{0}").with_ability(
        Ability::triggered(trigger, vec![], Effect::gain_life(n)).with_text("You gain life."),
    )
}

/// A free instant: `targets`, `effect`.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(id(name), name, "{0}").spell(targets, effect)
}

/// "Destroy target creature. You gain 3 life."
fn destroy_and_gain(targets: TargetSpec) -> CardDefinition {
    instant(
        "Smite",
        vec![targets],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}

fn bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

fn hand(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"))
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn cast_card(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = hand(s, player, name);
    cast_from(s, player, card, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

/// Pays an activated ability by sacrificing `what`.
fn sacrificing(what: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(what)],
        ..Payment::from_pool()
    }
}

// ----- 603.10a: leaves-the-battlefield abilities look back in time ---------

/// A creature: "Creatures you control have 'When this creature dies, you
/// gain 1 life.'"
fn granter() -> CardDefinition {
    creature("Granter", 2, 2).with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().you_control(),
        ability: Box::new(Ability::when_dies(Effect::gain_life(1))),
    }))
}

/// Rules 603.10a / 603.10: a board wipe destroys the creature granting a
/// "when this dies" ability together with the creatures it grants it to.
/// The game looks back to just before the event: every one of them had the
/// ability then (the granter included), so each one's triggers.
#[test]
fn a_board_wipe_kills_the_granter_and_those_it_grants_to() {
    let s = Scenario::new()
        .permanent(P0, granter())
        .permanent(P0, creature("Ox", 2, 2))
        .permanent(P0, creature("Elk", 2, 2))
        .hand(P0, &[DAY_OF_JUDGMENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast(&s, P0, &DAY_OF_JUDGMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.player(P0).graveyard.len() >= 3);
    assert_eq!(s.stack.len(), 3, "three granted dies triggers");
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 603.10a / 602.2b: sacrificing the granter to pay a cost: as it
/// last existed it had the granted "when this dies" ability, so it
/// triggers, and goes on the stack above the ability it paid for.
#[test]
fn sacrificing_the_granter_as_a_cost_triggers_its_granted_dies_ability() {
    let card = granter().with_ability(
        Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(2))
            .with_text("Sacrifice this creature: You gain 2 life."),
    );
    let s = Scenario::new().permanent(P0, card).build();
    let me = bf(&s, P0, "Granter");
    let ability = ability_index(&s, me, "Sacrifice");
    let s = activate(&s, P0, me, ability, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the ability and the dies trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21, "the dies trigger resolves first");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 603.10a: "abilities that trigger when a player sacrifices a
/// permanent" look back in time: a permanent with "whenever you sacrifice a
/// permanent" sacrificing itself sees its own sacrifice.
#[test]
fn a_whenever_you_sacrifice_ability_sees_its_own_sacrifice() {
    let altar = CardDefinition::artifact(id("Altar"), "Altar", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().you_control()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever you sacrifice a permanent, you gain 1 life."),
        )
        .with_ability(
            Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(2))
                .with_text("Sacrifice this artifact: You gain 2 life."),
        );
    let s = Scenario::new().permanent(P0, altar).build();
    let me = bf(&s, P0, "Altar");
    let ability = ability_index(&s, me, "Sacrifice this");
    let s = activate(&s, P0, me, ability, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 603.10a / 704.5d / 111.7: a creature token dies (it goes to the
/// graveyard, then ceases to exist as a state-based action): its own "when
/// this dies" ability and another permanent's "whenever a creature token
/// you control dies" both trigger, judging it as it was on the battlefield.
#[test]
fn a_dying_token_triggers_dies_abilities() {
    let token = CardDefinition::creature_token("Spirit", &[Color::White], &["Spirit"], 1, 1)
        .with_ability(Ability::when_dies(Effect::gain_life(1)));
    let maker = CardDefinition::artifact(id("Maker"), "Maker", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::create_tokens(token, 1),
        )
        .with_text("{0}: Create a token."),
    );
    let s = Scenario::new()
        .permanent(P0, maker)
        .permanent(
            P0,
            watcher(
                "Token Mourner",
                Trigger::dies(ObjectFilter::creature().you_control().token(true)),
                2,
            ),
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let maker = bf(&s, P0, "Maker");
    let s = resolve_top(&activate(&s, P0, maker, 0, vec![], Payment::from_pool()).unwrap());
    let spirit = bf(&s, P0, "Spirit Token");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(spirit)],
        Payment::from_pool(),
    ));
    assert!(s.object(spirit).is_none());
    assert!(
        s.find_in_graveyard_named(P0, "Spirit Token").is_none(),
        "the token ceased to exist"
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 603.10a / 707.2 / 400.7: a Clone that entered as a copy of a
/// creature with "when this dies" dies: it had that ability as it last
/// existed, so it triggers, though the card in the graveyard is a Clone
/// with no such ability.
#[test]
fn a_creature_that_was_a_copy_dies_with_the_copied_ability() {
    let mourner = creature("Mourner", 1, 1).with_ability(
        Ability::when_dies(Effect::gain_life(3))
            .with_text("When this creature dies, you gain 3 life."),
    );
    let s = Scenario::new()
        .permanent(P1, mourner)
        .hand(P0, &[CLONE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let original = bf(&s, P1, "Mourner");
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![original]);
    let copy = bf(&s, P0, "Mourner");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(copy)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &CLONE).is_some());
    assert_eq!(s.stack.len(), 1, "the copied dies ability");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 603.10a / 704.3 / 704.5f-g: state-based actions are checked
/// simultaneously, then again: a lord dealt lethal damage dies first, and
/// only then does the creature its bonus kept alive (base toughness 0) die.
/// The lord's "whenever another creature you control dies" looks back to
/// just before its own death, when the other creature was alive and the
/// lord was still there, but the other creature's death comes after the
/// lord left, so it never sees it; a separate "whenever a creature dies"
/// sees both.
#[test]
fn a_lords_dies_ability_doesnt_see_a_creature_dying_after_it() {
    let lord = creature("Lord", 2, 2)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().you_control().other(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().you_control().other()),
                vec![],
                Effect::gain_life(5),
            )
            .with_text("Whenever another creature you control dies, you gain 5 life."),
        );
    let s = Scenario::new()
        .permanent(P0, lord)
        .permanent(P0, creature("Wisp", 1, 0))
        .permanent(
            P1,
            watcher("Graveside", Trigger::dies(ObjectFilter::creature()), 1),
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lord = bf(&s, P0, "Lord");
    assert_eq!(s.toughness(bf(&s, P0, "Wisp")), Some(1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lord)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Lord").is_some());
    assert!(s.find_in_graveyard_named(P0, "Wisp").is_some());
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 20, "the lord saw no other creature die");
    assert_eq!(s.player(P1).life, 22, "both deaths seen by the watcher");
}

// ----- 603.10 / 603.2: other triggers; values of objects that left ----------

/// Rules 603.2 / 608.2b / 113.7a: "when this creature becomes the target of
/// a spell, sacrifice it": the ability triggers as the spell is cast and
/// resolves first; then the spell's only target is gone, so it doesn't
/// resolve at all — none of its effect happens (no life gained), and it's
/// put into its owner's graveyard.
#[test]
fn a_spell_whose_only_target_was_sacrificed_in_response_does_nothing() {
    let skittish = creature("Skittish", 2, 2).with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell, sacrifice it."),
    );
    let s = Scenario::new()
        .permanent(P1, skittish)
        .card_in_hand(P0, destroy_and_gain(TargetSpec::creature()))
        .build();
    let target = bf(&s, P1, "Skittish");
    let s = cast_card(&s, P0, "Smite", vec![Target::Object(target)]);
    assert_eq!(s.stack.len(), 2, "the spell and the targeted trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard_named(P1, "Skittish").is_some());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20, "the spell didn't resolve");
    assert!(s.find_in_graveyard_named(P0, "Smite").is_some());
}

/// Rules 608.2h / 603.2: "whenever a creature you control attacks, you gain
/// life equal to its power": the attacker destroyed before the trigger
/// resolves is read as it last existed (a +1/+1 counter counts).
#[test]
fn an_attack_trigger_reads_an_attacker_that_left_as_it_last_existed() {
    let rally = CardDefinition::enchantment(id("Rally"), "Rally", "{0}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().you_control()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever a creature you control attacks, you gain life equal to its power."),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, rally)
        .permanent(P0, creature("Raider", 2, 2))
        .counters(P0, &id("Raider"), CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let raider = bf(&s, P0, "Raider");
    let s = attack(&s, P0, &[raider], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(raider)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Raider").is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23, "it was a 3/3 as it last existed");
}

/// Rule 608.2h: "Sacrifice a creature: you gain life equal to the
/// sacrificed creature's power": the creature as it last existed on the
/// battlefield (its +1/+1 counter and a pump count), not the card in the
/// graveyard.
#[test]
fn the_power_of_a_sacrificed_creature_is_its_last_known_power() {
    let outlet = CardDefinition::artifact(id("Outlet"), "Outlet", "{0}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Sacrifice a creature: You gain life equal to the sacrificed creature's power."),
    );
    let s = Scenario::new()
        .permanent(P0, outlet)
        .permanent(P0, creature("Fodder", 2, 2))
        .counters(P0, &id("Fodder"), CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let fodder = bf(&s, P0, "Fodder");
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(fodder)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(fodder), Some(6));
    let outlet = bf(&s, P0, "Outlet");
    let s = resolve_top(&activate(&s, P0, outlet, 0, vec![], sacrificing(fodder)).unwrap());
    assert_eq!(s.player(P0).life, 26);
}

/// Rule 608.2h: likewise once its card has left the graveyard too, with the
/// ability still on the stack: neither its power there nor where it went.
#[test]
fn a_sacrificed_creature_whose_card_moved_on_is_judged_as_the_permanent() {
    let gain = |amount| Effect::GainLife {
        player: PlayerRef::Controller,
        amount,
    };
    let outlet =
        CardDefinition::artifact(id("Outlet"), "Outlet", "{0}").with_ability(Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            Effect::seq(vec![
                gain(Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Toughness,
                }),
                gain(Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPower,
                }),
            ]),
        ));
    let digger = instant(
        "Digger",
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, outlet)
        .permanent(P0, creature("Fodder", 2, 2))
        .counters(P0, &id("Fodder"), CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(P0, digger)
        .build();
    let fodder = bf(&s, P0, "Fodder");
    let outlet = bf(&s, P0, "Outlet");
    let s = activate(&s, P0, outlet, 0, vec![], sacrificing(fodder)).unwrap();
    let card = s.find_in_graveyard_named(P0, "Fodder").unwrap();
    let digger = s.find_in_hand_named(P0, "Digger").unwrap();
    let dig = cast_from(
        &s,
        P0,
        digger,
        vec![Target::Object(card)],
        Payment::default(),
    );
    let s = resolve_top(&dig.unwrap());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 20 + 3 + 3);
}

/// Rules 608.2h / 400.7j: "Exile target creature. You gain life equal to
/// its power": the creature left the battlefield earlier in the same
/// resolution, so its power is its last known information (with its +1/+1
/// counter), not the card's in exile.
#[test]
fn a_targets_power_after_it_left_is_its_last_known_power() {
    let swords = instant(
        "Swords",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P1, creature("Victim", 2, 2))
        .counters(P1, &id("Victim"), CounterKind::PlusOnePlusOne, 2)
        .card_in_hand(P0, swords)
        .build();
    let victim = bf(&s, P1, "Victim");
    let s = resolve_top(&cast_card(&s, P0, "Swords", vec![Target::Object(victim)]));
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).life, 24);
}

/// Rule 608.2h: "information from the game" is determined once, as the
/// effect is applied: "target creature gets +X/+X until end of turn, where
/// X is the number of creatures you control" keeps its bonus after that
/// number changes.
#[test]
fn a_number_from_the_game_is_determined_once() {
    let rally = instant(
        "Rally Cry",
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().you_control()),
                what: Aggregate::Count,
            },
            toughness: Amount::Fixed(0),
        },
    );
    let s = Scenario::new()
        .permanent(P0, creature("Hero", 1, 1))
        .permanent(P0, creature("Squire", 1, 1))
        .permanent(P0, creature("Page", 1, 1))
        .card_in_hand(P0, rally)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hero = bf(&s, P0, "Hero");
    let squire = bf(&s, P0, "Squire");
    let s = resolve_top(&cast_card(&s, P0, "Rally Cry", vec![Target::Object(hero)]));
    assert_eq!(s.power(hero), Some(4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(squire)],
        Payment::from_pool(),
    ));
    assert!(s.object(squire).is_none());
    assert_eq!(s.power(hero), Some(4), "still +3/+0");
}

// ----- 113.7a: abilities exist independently of their sources --------------

/// Rules 113.7a / 608.2h / 702.15b: "{0}: this creature deals damage equal
/// to its power to target player": destroyed in response, the source still
/// deals the damage — the creature as it last existed (power with its
/// counters; lifelink, so its controller gains that much).
#[test]
fn a_source_that_left_still_deals_its_damage_as_it_last_existed() {
    let pinger = creature("Pinger", 1, 1)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![TargetSpec::player()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{0}: This creature deals damage equal to its power to target player."),
        );
    let s = Scenario::new()
        .permanent(P0, pinger)
        .counters(P0, &id("Pinger"), CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pinger = bf(&s, P0, "Pinger");
    let ability = ability_index(&s, pinger, "deals damage");
    let s = activate(
        &s,
        P0,
        pinger,
        ability,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(pinger)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Pinger").is_some());
    assert_eq!(s.stack.len(), 1, "the ability is still on the stack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "it was a 3/3");
    assert_eq!(s.player(P0).life, 23, "lifelink, as it last existed");
}

// ----- 608.2b: targets checked on resolution -------------------------------

/// Rule 608.2b: a spell with two targets, one of which left the battlefield
/// in response, still resolves; the illegal target isn't affected, the
/// legal one is.
#[test]
fn a_spell_with_one_illegal_target_still_resolves_for_the_other() {
    let strike = instant(
        "Twin Strike",
        vec![TargetSpec::creature(), TargetSpec::player()],
        Effect::seq(vec![
            Effect::damage(2, 0),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Fixed(2),
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P1, creature("Runner", 2, 2))
        .card_in_hand(P0, strike)
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let runner = bf(&s, P1, "Runner");
    let s = cast_card(
        &s,
        P0,
        "Twin Strike",
        vec![Target::Object(runner), Target::Player(P1)],
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(runner)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_hand_named(P1, "Runner").is_some());
}

/// Rule 608.2b: "other changes to the game state may cause a target to no
/// longer be legal": a creature targeted as having power 2 or less that
/// grew to 5 in response is an illegal target, so the spell doesn't
/// resolve (the creature survives, no life is gained).
#[test]
fn a_target_whose_characteristics_changed_is_illegal() {
    let s = Scenario::new()
        .permanent(P0, creature("Pup", 2, 2))
        .card_in_hand(
            P0,
            destroy_and_gain(TargetSpec::object(ObjectFilter::creature().max_power(2))),
        )
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let pup = bf(&s, P0, "Pup");
    let s = cast_card(&s, P0, "Smite", vec![Target::Object(pup)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(pup)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(pup).is_some(), "not destroyed");
    assert_eq!(s.player(P0).life, 20, "the spell didn't resolve");
    assert!(s.find_in_graveyard_named(P0, "Smite").is_some());
}

// ----- 400.7: an object that changes zones is a new object -----------------

/// Rules 400.7 / 608.2b: a creature exiled and returned in response
/// (Cloudshift) is a new object, so a spell that targeted it has no legal
/// target and doesn't resolve.
#[test]
fn a_spell_loses_its_target_when_the_target_is_blinked() {
    let s = Scenario::new()
        .permanent(P0, creature("Pup", 2, 2))
        .card_in_hand(P0, destroy_and_gain(TargetSpec::creature()))
        .hand(P0, &[CLOUDSHIFT])
        .mana(P0, ManaType::White, 1)
        .build();
    let pup = bf(&s, P0, "Pup");
    let s = cast_card(&s, P0, "Smite", vec![Target::Object(pup)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(pup)],
        Payment::from_pool(),
    ));
    let pup = bf(&s, P0, "Pup");
    let s = resolve_top(&s);
    assert!(s.object(pup).is_some(), "the new object isn't destroyed");
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 400.7: "destroy it at the beginning of the next end step": a
/// delayed trigger about the target doesn't find it once it was exiled and
/// returned (a new object), so the returned creature survives.
#[test]
fn a_delayed_trigger_loses_track_of_a_blinked_permanent() {
    let doom = instant(
        "Doom",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 0),
            Effect::delayed(DelayedAt::NextEndStep, Effect::Destroy(Objects::Target(0))),
        ]),
    );
    let base = Scenario::new()
        .permanent(P0, creature("Pup", 2, 2))
        .card_in_hand(P0, doom)
        .hand(P0, &[CLOUDSHIFT])
        .mana(P0, ManaType::White, 1)
        .build();
    let pup = bf(&base, P0, "Pup");
    let s = resolve_top(&cast_card(&base, P0, "Doom", vec![Target::Object(pup)]));
    assert_eq!(s.power(pup), Some(5));
    // Without the blink, it's destroyed at the end step.
    let plain = advance_until(&s, |s| s.turn.step == Step::Cleanup || s.turn.number > 1);
    assert!(plain.find_in_graveyard_named(P0, "Pup").is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(pup)],
        Payment::from_pool(),
    ));
    let new = bf(&s, P0, "Pup");
    assert_eq!(s.power(new), Some(2), "the pump doesn't follow it either");
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup || s.turn.number > 1);
    assert!(s.object(new).is_some(), "the new object isn't destroyed");
}

/// Rules 603.6 / 400.7: "when this enters, put a +1/+1 counter on it": the
/// creature exiled and returned before the trigger resolves is a new
/// object, so that trigger does nothing; the return triggers its own, so
/// it ends with one counter, not two.
#[test]
fn an_enters_trigger_doesnt_follow_a_permanent_that_left_and_returned() {
    let grower = creature("Grower", 1, 1).with_ability(
        Ability::when_enters(Effect::plus_one_counters_on_self(1))
            .with_text("When this creature enters, put a +1/+1 counter on it."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, grower)
        .hand(P0, &[CLOUDSHIFT])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast_card(&s, P0, "Grower", vec![]));
    assert_eq!(s.stack.len(), 1, "its enters trigger");
    let first = bf(&s, P0, "Grower");
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(first)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2, "both enters triggers");
    let s = resolve_all(&s);
    let grower = bf(&s, P0, "Grower");
    assert_eq!(
        s.object(grower)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// "When this creature dies, return it to its owner's hand."
fn phoenix() -> CardDefinition {
    creature("Phoenix", 1, 1).with_ability(
        Ability::when_dies(Effect::ReturnToHand(Objects::This))
            .with_text("When this creature dies, return it to its owner's hand."),
    )
}

/// Rules 603.6c / 400.7e: a dies ability looks for the card only in the
/// first zone it went to: exiled from the graveyard in response, it isn't
/// returned from exile.
#[test]
fn a_dies_trigger_doesnt_follow_the_card_out_of_the_graveyard() {
    let purge = instant(
        "Purge",
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, phoenix())
        .card_in_hand(P0, purge)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bird = bf(&s, P0, "Phoenix");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bird)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard_named(P0, "Phoenix").unwrap();
    let s = resolve_top(&cast_card(&s, P0, "Purge", vec![Target::Object(card)]));
    let s = resolve_top(&s);
    assert!(s.find_in_hand_named(P0, "Phoenix").is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Rules 603.6 / 400.7: "this rule applies even if the object leaves the
/// zone and returns again before the ability resolves": the card exiled
/// from the graveyard and put back is a new object the dies ability
/// doesn't find.
#[test]
fn a_dies_trigger_doesnt_find_the_card_after_it_left_and_returned() {
    let churn = instant(
        "Churn",
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutIntoGraveyard(Objects::named("exiled")),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, phoenix())
        .card_in_hand(P0, churn)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bird = bf(&s, P0, "Phoenix");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bird)],
        Payment::from_pool(),
    ));
    let card = s.find_in_graveyard_named(P0, "Phoenix").unwrap();
    let s = resolve_top(&cast_card(&s, P0, "Churn", vec![Target::Object(card)]));
    let back = s.find_in_graveyard_named(P0, "Phoenix").expect("put back");
    assert_ne!(back, card);
    let s = resolve_top(&s);
    assert!(s.find_in_hand_named(P0, "Phoenix").is_none());
    assert!(s.find_in_graveyard_named(P0, "Phoenix").is_some());
}

/// Rules 603.6e / 400.7f / 704.5m: "when enchanted creature dies, return
/// this card to its owner's hand": the Aura goes to the graveyard as a
/// state-based action after the creature dies, and the ability finds it
/// there.
#[test]
fn an_aura_finds_itself_in_the_graveyard_after_the_enchanted_creature_dies() {
    let aura = CardDefinition::aura(id("Bond"), "Bond", "{0}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When enchanted creature dies, return this card to its owner's hand."),
        );
    let s = Scenario::new()
        .permanent(P0, creature("Host", 2, 2))
        .card_in_hand(P0, aura)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let host = bf(&s, P0, "Host");
    let s = resolve_top(&cast_card(&s, P0, "Bond", vec![Target::Object(host)]));
    assert!(s.find_on_battlefield_named(P0, "Bond").is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(host)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Bond").is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand_named(P0, "Bond").is_some());
}

/// Rule 400.7j: "if the cost of a spell or ability causes an object to move
/// to a public zone, that spell or ability's effects can find that
/// object": "Sacrifice a creature: return the sacrificed card to its
/// owner's hand."
#[test]
fn an_ability_finds_the_card_its_cost_moved() {
    let recall = CardDefinition::artifact(id("Recall"), "Recall", "{0}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            Effect::ReturnToHand(Objects::PaidForCost),
        )
        .with_text("Sacrifice a creature: Return the sacrificed card to its owner's hand."),
    );
    let s = Scenario::new()
        .permanent(P0, recall)
        .permanent(P0, creature("Fodder", 2, 2))
        .build();
    let fodder = bf(&s, P0, "Fodder");
    let recall = bf(&s, P0, "Recall");
    let s = activate(&s, P0, recall, 0, vec![], sacrificing(fodder)).unwrap();
    assert!(s.find_in_graveyard_named(P0, "Fodder").is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand_named(P0, "Fodder").is_some());
}

/// Rules 400.7 / 400.7j: what an ability finds is what its own cost moved,
/// not what the cost of a mana ability activated for it did: a creature
/// sacrificed for the mana that pays for "{1}: Return this creature to its
/// owner's hand" is a new object in the graveyard, and stays there.
#[test]
fn an_ability_does_not_find_its_source_sacrificed_for_its_mana() {
    let altar =
        CardDefinition::artifact(id("Altar"), "Altar", "{0}").with_ability(Ability::mana_ability(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
        ));
    let homing = creature("Homing", 2, 2).with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}: Return this creature to its owner's hand."),
    );
    let s = Scenario::new()
        .permanent(P0, altar)
        .permanent(P0, homing)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let homing = bf(&s, P0, "Homing");
    // With other mana, it's returned.
    let returned = activate(&s, P0, homing, 0, vec![], Payment::default()).unwrap();
    let returned = resolve_top(&returned);
    assert!(returned.find_in_hand_named(P0, "Homing").is_some());
    let mut source = ManaSource::new(bf(&s, P0, "Altar"), 0, None);
    source.costs = vec![AdditionalCost::Sacrifice(homing)];
    let paid = Payment {
        mana_sources: vec![source],
        ..Payment::default()
    };
    let s = activate(&s, P0, homing, 0, vec![], paid).unwrap();
    assert!(s.find_in_graveyard_named(P0, "Homing").is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard_named(P0, "Homing").is_some());
}

// ----- 603.6a/b/d: enters triggers judge the event after it -----------------

/// "Whenever a creature with power 3 or greater you control enters, you
/// gain 1 life."
fn big_watcher() -> CardDefinition {
    watcher(
        "Big Watcher",
        Trigger::enters(ObjectFilter::creature().you_control().min_power(3)),
        1,
    )
}

/// Rules 603.6b / 603.10: an enters trigger looks at the permanent after
/// the event, with the continuous effects that apply to it then: a 2/2
/// entering under a +1/+1 anthem is a 3/3 the moment it's there.
#[test]
fn an_enters_trigger_sees_continuous_effects_on_the_newcomer() {
    let anthem = CardDefinition::enchantment(id("Anthem"), "Anthem", "{0}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().you_control(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        }),
    );
    let s = Scenario::new()
        .permanent(P0, anthem)
        .permanent(P0, big_watcher())
        .card_in_hand(P0, creature("Cub", 2, 2))
        .build();
    let s = resolve_top(&cast_card(&s, P0, "Cub", vec![]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 603.6d: "enters with a +1/+1 counter" is a static ability whose
/// effect is part of the event that puts the permanent onto the
/// battlefield, so an enters trigger sees the counter.
#[test]
fn enters_with_counters_is_part_of_the_entering_event() {
    let cub =
        creature("Cub", 2, 2).with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }));
    let s = Scenario::new()
        .permanent(P0, big_watcher())
        .card_in_hand(P0, cub)
        .build();
    let s = resolve_top(&cast_card(&s, P0, "Cub", vec![]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 603.6a: each time an event puts permanents onto the battlefield,
/// every permanent there, the newcomers included, is checked: two
/// creatures with "whenever another creature you control enters" entering
/// together each see the other.
#[test]
fn creatures_entering_together_see_each_other() {
    let token = CardDefinition::creature_token("Herald", &[Color::White], &["Spirit"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().you_control().other()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever another creature you control enters, you gain 1 life."),
        );
    let muster = instant("Muster", vec![], Effect::create_tokens(token, 2));
    let s = Scenario::new().card_in_hand(P0, muster).build();
    let s = resolve_top(&cast_card(&s, P0, "Muster", vec![]));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 22);
}

// ----- 603.4: intervening "if" ---------------------------------------------

/// Rule 603.4: "whenever a creature you control dies, if you control a
/// creature, you gain 3 life": the condition is checked as it triggers and
/// again as it resolves. The first death triggers it (another creature
/// remains); that creature dying in response makes it do nothing, and its
/// own death doesn't trigger it (no creature then).
#[test]
fn an_intervening_if_is_checked_as_it_triggers_and_as_it_resolves() {
    let vigil = CardDefinition::enchantment(id("Vigil"), "Vigil", "{0}").with_ability(
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::creature().you_control()),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().you_control()),
                    what: Aggregate::Count,
                },
                n: 1,
            },
            vec![],
            Effect::gain_life(3),
        )
        .with_text(
            "Whenever a creature you control dies, if you control a creature, you gain 3 life.",
        ),
    );
    let base = Scenario::new()
        .permanent(P0, vigil)
        .permanent(P0, creature("Ox", 2, 2))
        .permanent(P0, creature("Elk", 2, 2))
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ox = bf(&base, P0, "Ox");
    let elk = bf(&base, P0, "Elk");
    let s = resolve_top(&cast(
        &base,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ox)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "it triggered: the Elk remains");
    assert_eq!(resolve_top(&s).player(P0).life, 23);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(elk)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the Elk's death didn't trigger it");
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20, "false as it resolved");
}

// ----- 603.10a: more leaves-the-battlefield look-back ----------------------

/// "Destroy all creatures and enchantments."
fn purify() -> CardDefinition {
    CardDefinition::sorcery(id("Purify"), "Purify", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Enchantment]),
        )),
    )
}

/// Rules 603.10a / 613.1f: an enchantment granting "when this creature
/// dies, you gain 1 life" is destroyed together with the creatures: they
/// had the ability just before the event, so each triggers.
#[test]
fn a_noncreature_granter_destroyed_with_the_creatures_still_grants() {
    let banner = CardDefinition::enchantment(id("Banner"), "Banner", "{0}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(Ability::when_dies(Effect::gain_life(1))),
        }),
    );
    let s = Scenario::new()
        .permanent(P0, banner)
        .permanent(P0, creature("Ox", 2, 2))
        .permanent(P0, creature("Elk", 2, 2))
        .card_in_hand(P0, purify())
        .build();
    let s = resolve_top(&cast_card(&s, P0, "Purify", vec![]));
    assert!(s.find_in_graveyard_named(P0, "Banner").is_some());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 603.10a / 704.5m: "enchanted creature has 'when this creature
/// dies, you gain 2 life'": the creature dies with the ability (the Aura
/// leaves only afterwards, as a state-based action).
#[test]
fn an_aura_granted_dies_ability_triggers() {
    let aura = CardDefinition::aura(id("Blessing"), "Blessing", "{0}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::when_dies(Effect::gain_life(2))),
        }));
    let s = Scenario::new()
        .permanent(P0, creature("Host", 2, 2))
        .card_in_hand(P0, aura)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let host = bf(&s, P0, "Host");
    let s = resolve_top(&cast_card(&s, P0, "Blessing", vec![Target::Object(host)]));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(host)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Blessing").is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 603.10a / 613.1f: a creature that had lost all its abilities when
/// it died had no "when this dies" ability as it last existed, so nothing
/// triggers (though its card in the graveyard has the ability).
#[test]
fn a_creature_without_its_abilities_as_it_died_doesnt_trigger() {
    let hush = instant(
        "Hush",
        vec![TargetSpec::creature()],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    );
    let mourner = creature("Mourner", 2, 2).with_ability(
        Ability::when_dies(Effect::gain_life(3))
            .with_text("When this creature dies, you gain 3 life."),
    );
    let s = Scenario::new()
        .permanent(P0, mourner)
        .card_in_hand(P0, hush)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mourner = bf(&s, P0, "Mourner");
    let s = resolve_top(&cast_card(&s, P0, "Hush", vec![Target::Object(mourner)]));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mourner)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Mourner").is_some());
    assert!(s.stack.is_empty(), "no dies trigger");
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 603.10a / 603.3a: a creature's dies ability is controlled by the
/// player who controlled it as it last existed, not its owner.
#[test]
fn a_stolen_creatures_dies_ability_is_its_last_controllers() {
    let mourner = creature("Mourner", 2, 2).with_ability(
        Ability::when_dies(Effect::gain_life(3))
            .with_text("When this creature dies, you gain 3 life."),
    );
    let s = Scenario::new()
        .permanent(P0, mourner)
        .hand(P0, &[HARMLESS_OFFERING, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let mourner = bf(&s, P0, "Mourner");
    let s = give_away(&s, P0, mourner);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mourner)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard_named(P0, "Mourner").is_some(),
        "its owner's graveyard"
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 23);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 603.10a / 608.2h: a lord and the creature it pumps are destroyed
/// together; "whenever a creature you control dies, you gain life equal to
/// its power" reads the creature as it last existed, with the lord's bonus
/// (the lord was still there just before the event).
#[test]
fn a_creature_dying_with_its_lord_had_the_lords_bonus() {
    let lord =
        creature("Lord", 1, 1).with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().you_control().other(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        }));
    let tally = CardDefinition::artifact(id("Tally"), "Tally", "{0}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().named("Ox")),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever a creature you control dies, you gain life equal to its power."),
    );
    let s = Scenario::new()
        .permanent(P0, lord)
        .permanent(P0, creature("Ox", 2, 2))
        .permanent(P0, tally)
        .hand(P0, &[DAY_OF_JUDGMENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24, "the Ox was a 4/2");
}

/// Rule 608.2h: "if the effect has moved it from a public zone to a hidden
/// zone, the effect uses the object's last known information": "put target
/// creature on top of its owner's library, then you gain life equal to its
/// power" reads the creature with its counters.
#[test]
fn a_target_moved_to_a_hidden_zone_is_read_by_last_known_information() {
    let tuck = instant(
        "Tuck",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P1, creature("Victim", 1, 1))
        .counters(P1, &id("Victim"), CounterKind::PlusOnePlusOne, 3)
        .card_in_hand(P0, tuck)
        .build();
    let victim = bf(&s, P1, "Victim");
    let s = resolve_top(&cast_card(&s, P0, "Tuck", vec![Target::Object(victim)]));
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P0).life, 24);
}

/// Rules 608.2h / 113.7a: "sacrifice this creature: you gain life equal to
/// the number of +1/+1 counters on it": its counters as it last existed.
#[test]
fn a_sacrificed_sources_counters_are_read_as_it_last_existed() {
    let hoard = creature("Hoard", 0, 0).with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        )
        .with_text(
            "Sacrifice this creature: You gain life equal to the number of +1/+1 counters on it.",
        ),
    );
    let s = Scenario::new()
        .permanent(P0, hoard)
        .counters(P0, &id("Hoard"), CounterKind::PlusOnePlusOne, 4)
        .build();
    let hoard = bf(&s, P0, "Hoard");
    let s = resolve_top(&activate(&s, P0, hoard, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 24);
}

/// Rules 603.6c / 603.10a: an ability that triggers on a card being put
/// into a graveyard "from anywhere" is never a leaves-the-battlefield
/// ability, so it doesn't look back: a creature with it dying together
/// with another creature sees neither death (it's no longer on the
/// battlefield after the event), while the same ability on a permanent
/// that stays sees both.
#[test]
fn a_from_anywhere_ability_doesnt_look_back() {
    let trigger = |n| {
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
                FilterZone::Any,
            ),
            vec![],
            Effect::gain_life(n),
        )
        .with_text(
            "Whenever a creature card is put into your graveyard from anywhere, you gain life.",
        )
    };
    let s = Scenario::new()
        .permanent(P0, creature("Gravewatcher", 1, 1).with_ability(trigger(1)))
        .permanent(
            P0,
            CardDefinition::enchantment(id("Shrine"), "Shrine", "{0}").with_ability(trigger(10)),
        )
        .permanent(P0, creature("Ox", 2, 2))
        .hand(P0, &[DAY_OF_JUDGMENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.stack.len(),
        2,
        "only the Shrine's, once per creature card"
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 40);
}

/// Rule 603.10: an ability that doesn't look back triggers only if its
/// permanent is still on the battlefield once the simultaneous events are
/// over, whichever of the permanents is moved first; the abilities that do
/// trigger keep the order they'd have.
#[test]
fn a_from_anywhere_ability_goes_with_its_permanent_whichever_moves_first() {
    let trigger = |one_or_more: bool, n| {
        let event = EventFilter::new(EventKind::ZoneChange)
            .to(FilterZone::Graveyard)
            .object(ObjectFilter::card_in_graveyard().you_own());
        let trigger = match one_or_more {
            true => Trigger::OneOrMore(event),
            false => Trigger::On(event),
        };
        Ability::triggered(trigger, vec![], Effect::gain_life(n))
    };
    let shrine = |name: &str, ability| {
        CardDefinition::enchantment(id(name), name, "{0}").with_ability(ability)
    };
    for one_or_more in [false, true] {
        let s = Scenario::new()
            .permanent(P0, creature("Ox", 2, 2))
            .permanent(
                P0,
                creature("Gravewatcher", 1, 1).with_ability(trigger(one_or_more, 1)),
            )
            .permanent(P0, creature("Goat", 2, 2))
            .permanent(P0, shrine("Shrine", trigger(true, 10)))
            .hand(P0, &[DAY_OF_JUDGMENT])
            .mana(P0, ManaType::White, 4)
            .build();
        // The three creatures at once; the sorcery itself comes after, so
        // the Shrine sees two events.
        let day = cast(&s, P0, &DAY_OF_JUDGMENT, vec![], Payment::from_pool());
        let s = resolve_top(&day);
        assert_eq!(s.stack.len(), 2, "one or more: {one_or_more}");
        let s = resolve_all(&s);
        assert_eq!(s.player(P0).life, 40, "one or more: {one_or_more}");
    }
    // Lethal damage to both, found by one check of state-based actions.
    let mut s = Scenario::new()
        .permanent(P0, creature("Ox", 2, 2))
        .permanent(
            P0,
            creature("Gravewatcher", 1, 1).with_ability(trigger(false, 1)),
        )
        .build();
    for name in ["Ox", "Gravewatcher"] {
        let o = bf(&s, P0, name);
        s.object_mut(o).unwrap().damage = 2;
    }
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::default()).unwrap();
    assert!(s.find_in_graveyard_named(P0, "Gravewatcher").is_some());
    assert!(s.stack.is_empty());
}

/// Rule 603.10a: "whenever a card leaves your graveyard" looks back in time,
/// so a permanent exiled together with the card sees it leave, whichever is
/// moved first.
#[test]
fn a_leaves_your_graveyard_ability_looks_back() {
    let watcher = |n| {
        creature(
            if n == 1 {
                "Crypt Keeper"
            } else {
                "Other Keeper"
            },
            1,
            1,
        )
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
            ),
            vec![],
            Effect::gain_life(n),
        ))
    };
    for permanent_first in [true, false] {
        let mut both = vec![
            TargetSpec::object(ObjectFilter::permanent()),
            TargetSpec::object(ObjectFilter::card_in_graveyard()),
        ];
        if !permanent_first {
            both.reverse();
        }
        let exile_both = CardDefinition::sorcery(id("Take Both"), "Take Both", "{0}")
            .spell(both, Effect::exile(Objects::EachTarget));
        let s = Scenario::new()
            .permanent(P0, watcher(1))
            .permanent(P0, watcher(10))
            .graveyard(P0, &[FOREST])
            .card_in_hand(P0, exile_both)
            .build();
        let keeper = Target::Object(bf(&s, P0, "Crypt Keeper"));
        let card = Target::Object(s.player(P0).graveyard[0]);
        let targets = match permanent_first {
            true => vec![keeper, card],
            false => vec![card, keeper],
        };
        let spell = s.find_in_hand_named(P0, "Take Both").unwrap();
        let s = apply(
            &s,
            GameAction::cast(P0, spell).targets(targets).build(),
            &ApplyFlags::default(),
        )
        .unwrap();
        let s = resolve_all(&s);
        assert_eq!(s.exile.len(), 2);
        assert_eq!(s.player(P0).life, 31, "{permanent_first}");
    }
}

/// Rules 603.10a / 506.4: "whenever an attacking creature dies": the
/// creature left combat as it left the battlefield, but it was attacking
/// as it last existed, so the ability triggers.
#[test]
fn an_attacking_creature_dies_as_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(
            P1,
            watcher(
                "Ambush",
                Trigger::dies(ObjectFilter::creature().attacking()),
                3,
            ),
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let raider = bf(&s, P0, "Raider");
    let s = attack(&s, P0, &[raider], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(raider)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 23);
}

/// Rules 603.10a / 509.1: "whenever a blocking creature dies": a blocker
/// killed by the attacker's combat damage was blocking as it last existed.
#[test]
fn a_blocking_creature_dies_as_a_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Brute", 4, 4))
        .permanent(P1, creature("Wall", 1, 1))
        .permanent(
            P0,
            watcher(
                "Trophy",
                Trigger::dies(ObjectFilter::creature().is_blocking()),
                3,
            ),
        )
        .build();
    let brute = bf(&s, P0, "Brute");
    let wall = bf(&s, P1, "Wall");
    let s = attack(&s, P0, &[brute], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, wall, brute);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert!(s.find_in_graveyard_named(P1, "Wall").is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 608.2h / 707.2: "whenever a creature you control dies, create a
/// token that's a copy of it": a Clone that was copying another creature
/// is copied as it last existed (the creature it copied), not as the
/// Clone card in the graveyard.
#[test]
fn a_token_copy_of_a_dead_copy_copies_what_it_was() {
    let vat = CardDefinition::artifact(id("Vat"), "Vat", "{0}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control()),
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Triggering,
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions::default(),
                tapped: false,
            },
        )
        .with_text("Whenever a creature you control dies, create a token that's a copy of it."),
    );
    let s = Scenario::new()
        .permanent(P1, creature("Model", 3, 3))
        .permanent(P0, vat)
        .hand(P0, &[CLONE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let model = bf(&s, P1, "Model");
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![model]);
    let copy = bf(&s, P0, "Model");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(copy)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &CLONE).is_some());
    let s = resolve_top(&s);
    let token = bf(&s, P0, "Model");
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(3)));
}

/// Rules 603.10a / 608.2h: an artifact animated into a creature until end
/// of turn dies as a creature: "whenever a creature dies" triggers for it
/// (it was a creature as it last existed), though the card in the
/// graveyard isn't a creature card.
#[test]
fn an_animated_artifact_dies_as_a_creature() {
    let golem = CardDefinition::artifact(id("Golem"), "Golem", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((2, 2)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("{0}: This artifact becomes a 2/2 artifact creature until end of turn."),
    );
    let s = Scenario::new()
        .permanent(P0, golem)
        .permanent(
            P1,
            watcher("Graveside", Trigger::dies(ObjectFilter::creature()), 1),
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let golem = bf(&s, P0, "Golem");
    let s = resolve_top(&activate(&s, P0, golem, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(golem), Some(2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(golem)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Golem").is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 21);
}

/// Rule 608.2b: "target creature you control": the creature changed
/// controller in response, so it's no longer a legal target and the spell
/// doesn't resolve.
#[test]
fn a_target_that_changed_controller_is_illegal() {
    let offering = instant(
        "Offering",
        vec![TargetSpec::opponent(), TargetSpec::creature().you_control()],
        Effect::GainControl {
            what: Objects::Target(1),
            player: PlayerRef::Target(0),
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .permanent(P0, creature("Pup", 2, 2))
        .card_in_hand(P0, destroy_and_gain(TargetSpec::creature().you_control()))
        .card_in_hand(P0, offering)
        .build();
    let pup = bf(&s, P0, "Pup");
    let s = cast_card(&s, P0, "Smite", vec![Target::Object(pup)]);
    let s = resolve_top(&cast_card(
        &s,
        P0,
        "Offering",
        vec![Target::Player(P1), Target::Object(pup)],
    ));
    assert_eq!(s.object(pup).map(|o| o.controller), Some(P1));
    let s = resolve_top(&s);
    assert!(s.object(pup).is_some(), "not destroyed");
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 603.10a / 603.2c: a permanent that stays on the battlefield had
/// "whenever this creature enters or another creature you control dies"
/// granted by an enchantment destroyed together with another creature:
/// leaves-the-battlefield abilities are those it had just before the
/// event, also when the dies pattern is one alternative of the trigger
/// condition.
#[test]
fn a_survivors_granted_either_or_dies_ability_looks_back() {
    let banner = CardDefinition::enchantment(id("Banner"), "Banner", "{0}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::AnyOf(vec![
                        Trigger::this_enters(),
                        Trigger::dies(ObjectFilter::creature().you_control().other()),
                    ]),
                    vec![],
                    Effect::gain_life(1),
                )
                .with_text(
                    "Whenever this creature enters or another creature you control dies, you gain 1 life.",
                ),
            ),
        }),
    );
    let s = Scenario::new()
        .permanent(P0, banner)
        .permanent(
            P0,
            creature("Survivor", 2, 2).with_keywords(&[Keyword::Indestructible]),
        )
        .permanent(P0, creature("Ox", 2, 2))
        .card_in_hand(P0, purify())
        .build();
    let s = resolve_top(&cast_card(&s, P0, "Purify", vec![]));
    assert!(s.find_on_battlefield_named(P0, "Survivor").is_some());
    assert!(s.find_in_graveyard_named(P0, "Banner").is_some());
    assert_eq!(s.stack.len(), 1, "the Survivor saw the Ox die");
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 603.6a / 704.5f: a 0/0 creature enters and dies at once as a
/// state-based action: its enters ability still triggered (the event
/// happened), and so does a "whenever a creature dies" ability.
#[test]
fn a_creature_that_dies_on_entering_still_triggers_its_enters_ability() {
    let husk = creature("Husk", 0, 0).with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    );
    let s = Scenario::new()
        .permanent(
            P0,
            watcher("Graveside", Trigger::dies(ObjectFilter::creature()), 1),
        )
        .card_in_hand(P0, husk)
        .build();
    let s = resolve_top(&cast_card(&s, P0, "Husk", vec![]));
    assert!(s.find_in_graveyard_named(P0, "Husk").is_some());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 608.2b / 113.7a: as targets are checked on resolution, "if the
/// source of an ability has left the zone it was in, its last known
/// information is used": "destroy target creature with power less than or
/// equal to this creature's power" still finds its target legal after the
/// source (a 3/3 by its counters) died in response.
#[test]
fn a_target_restriction_reads_a_source_that_left_by_last_known_information() {
    let hunter = creature("Hunter", 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "{0}: Destroy target creature with power less than or equal to this creature's power.",
        ),
    );
    let s = Scenario::new()
        .permanent(P0, hunter)
        .counters(P0, &id("Hunter"), CounterKind::PlusOnePlusOne, 2)
        .permanent(P1, creature("Prey", 3, 3))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hunter = bf(&s, P0, "Hunter");
    let prey = bf(&s, P1, "Prey");
    let s = activate(
        &s,
        P0,
        hunter,
        0,
        vec![Target::Object(prey)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hunter)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Hunter").is_some());
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard_named(P1, "Prey").is_some(),
        "the Hunter was a 3/3 as it last existed"
    );
}

/// Rules 603.4 / 608.2h: "whenever a creature you control dies, if it had
/// power 3 or greater, you gain 3 life": the intervening "if" is checked as
/// it triggers and again as it resolves, both times about the creature as
/// it last existed on the battlefield (a 2/2 card with a +1/+1 counter).
#[test]
fn an_intervening_if_about_a_creature_that_died_reads_it_as_it_last_existed() {
    let elegy = CardDefinition::enchantment(id("Elegy"), "Elegy", "{0}").with_ability(
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::creature().you_control()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::creature().min_power(3),
            },
            vec![],
            Effect::gain_life(3),
        )
        .with_text(
            "Whenever a creature you control dies, if it had power 3 or greater, you gain 3 life.",
        ),
    );
    let s = Scenario::new()
        .permanent(P0, elegy)
        .permanent(P0, creature("Ox", 2, 2))
        .counters(P0, &id("Ox"), CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ox = bf(&s, P0, "Ox");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ox)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 400.7d / 400.7: "when this creature enters, you gain life equal to
/// the amount of mana spent to cast it": a permanent's ability can refer to
/// the spell it was as it resolved; once it has been exiled and returned it
/// is a new object that wasn't cast, so its new enters ability finds no
/// mana spent.
#[test]
fn a_permanent_remembers_the_spell_it_was_until_it_changes_zones() {
    let tithe = CardDefinition::creature(id("Tithe"), "Tithe", "{2}{G}", &["Beast"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaSpentToCast,
                },
            })
            .with_text("When this creature enters, you gain life equal to the amount of mana spent to cast it."),
        );
    let s = Scenario::new()
        .card_in_hand(P0, tithe)
        .hand(P0, &[CLOUDSHIFT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let card = hand(&s, P0, "Tithe");
    let pool: Vec<usize> = (0..3).collect();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool().with_pool(pool))
            .build(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let tithe = bf(&s, P0, "Tithe");
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(tithe)],
        Payment::from_pool(),
    ));
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 23, "the new object wasn't cast");
}

/// Rules 400.7j / 608.2h: "return target creature card from your graveyard
/// to the battlefield; you gain life equal to that creature's toughness"
/// reads the creature on the battlefield, where it now is, not the card it
/// was in the graveyard (Cleric Class's ruling: "its toughness as it exists
/// on the battlefield, which may be different than its toughness in the
/// graveyard"): with "creatures you control get +0/+2", a 2/2 gains 4.
#[test]
fn life_equal_to_a_returned_creatures_toughness_reads_it_on_the_battlefield() {
    let bulwark = CardDefinition::enchantment(id("Bulwark"), "Bulwark", "{0}").with_ability(
        Ability::anthem(ObjectFilter::creature().you_control(), 0, 2),
    );
    let raise = instant(
        "Raise",
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::named("entered"),
                    what: Quantity::Toughness,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, bulwark)
        .card_in_graveyard(P0, creature("Ghost", 2, 2))
        .card_in_hand(P0, raise)
        .build();
    let ghost = s.player(P0).graveyard[0];
    let s = resolve_all(&cast_card(&s, P0, "Raise", vec![Target::Object(ghost)]));
    let ghost = bf(&s, P0, "Ghost");
    assert_eq!(s.toughness(ghost), Some(4));
    assert_eq!(s.player(P0).life, 24);
}

/// Rules 608.2h / 113.7a: "a card that shares a card type with it", where
/// "it" is a spell the resolving ability names that has already left the
/// stack (exiled by an earlier part of this resolution, or by an earlier
/// resolution): the spell is judged as it last existed on the stack.
#[test]
fn rule_608_2h_shares_judges_a_named_object_that_left_as_it_last_existed() {
    let swap = CardDefinition::instant(OracleId::new("test-swap"), "Swap", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::ExileFromTopUntil {
                player: PlayerRef::Controller,
                until: mtg_engine::effect::ExileUntil::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).shares(
                        SharedQuality::CardType,
                        ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                    ),
                ),
                with_source: false,
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, swap)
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
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-swap"),
        vec![Target::Object(bolt)],
        Payment::default(),
    ));
    // The Bears and the Shock (an instant, like the Bolt was) are exiled;
    // the Forest stays.
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(exiled_owned_by(&s, P0).len() >= 3);
}

/// Rules 608.2h / 400.7j: "Exile target creature. Its controller gains life
/// equal to its power" (Swords to Plowshares): the exiled card is found in
/// exile, but "its controller" and "its power" are about the creature it
/// was, as it last existed on the battlefield: the player who had stolen
/// it gains life equal to its pumped power, not its owner.
#[test]
fn rule_608_2h_a_followed_exiled_targets_controller_and_power_are_last_known() {
    let steal = instant(
        "Steal",
        vec![TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    );
    let pump = instant(
        "Pump",
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    );
    let swords = instant(
        "Swords",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P1, creature("Pup", 2, 2))
        .card_in_hand(P0, steal)
        .card_in_hand(P0, pump)
        .card_in_hand(P0, swords)
        .build();
    let pup = bf(&s, P1, "Pup");
    let s = resolve_top(&cast_card(&s, P0, "Steal", vec![Target::Object(pup)]));
    let s = resolve_top(&cast_card(&s, P0, "Pump", vec![Target::Object(pup)]));
    assert_eq!(s.object(pup).map(|o| o.controller), Some(P0));
    assert_eq!(s.power(pup), Some(5));
    let s = resolve_top(&cast_card(&s, P0, "Swords", vec![Target::Object(pup)]));
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P1).life, 20, "not its owner");
    assert_eq!(
        s.player(P0).life,
        25,
        "its controller, its power as it last existed"
    );
}

/// Rules 601.2c / 601.2h / 602.2b: targets are chosen before costs are paid,
/// and what triggers on becoming a target triggers then. So a creature
/// sacrificed to pay for the spell or ability that targets it had become its
/// target, and one that watches for that saw it; one sacrificed for a spell
/// that targets something else had not.
#[test]
fn a_creature_sacrificed_for_the_spell_that_targets_it_became_its_target() {
    let when_targeted = |name: &str, what: ObjectFilter, life: i32| {
        creature(name, 2, 2).with_ability(
            Ability::triggered(
                Trigger::targeted(what, Who::Any),
                vec![],
                Effect::gain_life(life),
            )
            .with_text("You gain life."),
        )
    };
    let sacrifice = || Cost::SacrificeMatching(ObjectFilter::creature());
    let fling = CardDefinition::sorcery(id("Fling"), "Fling", "{0}")
        .with_ability(Ability::AdditionalCost(sacrifice()))
        .spell(vec![TargetSpec::creature()], Effect::seq(vec![]));
    let altar =
        CardDefinition::artifact(id("Altar"), "Altar", "{0}").with_ability(Ability::activated(
            vec![sacrifice()],
            vec![TargetSpec::creature()],
            Effect::seq(vec![]),
        ));
    let s = Scenario::new()
        .permanent(P0, when_targeted("Hero", ObjectFilter::attached_self(), 1))
        .permanent(
            P0,
            when_targeted("Friend", ObjectFilter::creature().you_control().other(), 10),
        )
        .permanent(P0, altar)
        .card_in_hand(P0, fling)
        .build();
    let (hero, friend) = (bf(&s, P0, "Hero"), bf(&s, P0, "Friend"));
    let gained = |by_spell: bool, target: ObjectId, sacrificed: ObjectId| {
        let targets = vec![Target::Object(target)];
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(sacrificed)],
            ..Payment::default()
        };
        let s = if by_spell {
            cast_from(&s, P0, hand(&s, P0, "Fling"), targets, payment)
        } else {
            activate(&s, P0, bf(&s, P0, "Altar"), 0, targets, payment)
        };
        resolve_all(&s.unwrap()).player(P0).life - 20
    };
    for by_spell in [true, false] {
        assert_eq!(
            gained(by_spell, hero, hero),
            11,
            "itself, and its friend saw"
        );
        assert_eq!(
            gained(by_spell, hero, friend),
            11,
            "its friend saw, then left"
        );
        assert_eq!(
            gained(by_spell, friend, hero),
            0,
            "only its friend was targeted"
        );
        assert_eq!(
            gained(by_spell, friend, friend),
            0,
            "it only watches others"
        );
    }
}
