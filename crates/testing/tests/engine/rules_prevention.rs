//! Prevention and redirection (rules 614.9, 615.5, 615.8-615.10, 615.13).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::effect::That;
use mtg_engine::*;

/// P1 (active) casts Lightning Bolt at P0 and passes; P0 has priority.
fn bolt_at_p0(sc: Scenario) -> (GameState, ObjectId) {
    let s = sc
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack.last().unwrap().source_object();
    (
        apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap(),
        bolt,
    )
}

/// Passes until the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Rule 615.5: a static prevention ability's additional effect can name
/// the source of the prevented damage ("the source's controller draws
/// cards equal to the damage prevented this way", Swans of Bryn Argoll):
/// P1's Lightning Bolt, P1 draws three.
#[test]
fn rule_615_5_the_prevented_damages_source_in_the_additional_effect() {
    let s = Scenario::new()
        .battlefield(P0, &[SWANS_OF_BRYN_ARGOLL])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .active_player(P1)
        .build();
    let swans = s.find_on_battlefield(P0, &SWANS_OF_BRYN_ARGOLL).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(swans)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.object(swans).unwrap().damage, 0);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Rules 609.7 / 615.8 / 615.9: Circle of Protection: Red prevents the
/// next damage from the chosen red source.
#[test]
fn circle_of_protection_red() {
    let (s, bolt) = bolt_at_p0(
        Scenario::new()
            .battlefield(P0, &[CIRCLE_OF_PROTECTION_RED])
            .mana(P0, ManaType::Colorless, 1),
    );
    let cop = s
        .find_on_battlefield(P0, &CIRCLE_OF_PROTECTION_RED)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, cop, 0, vec![], Payment::from_pool()).unwrap());
    // The Bolt is the only red source, so there's nothing to choose.
    assert!(s.pending.is_none());
    let shielded = s
        .continuous_effects
        .iter()
        .any(|e| e.affected == vec![bolt]);
    assert!(shielded, "the shield is tied to the Bolt");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 615.5: Reverse Damage's prevention has an additional effect that
/// uses the amount prevented.
#[test]
fn reverse_damage() {
    let (s, bolt) = bolt_at_p0(Scenario::new().hand(P0, &[REVERSE_DAMAGE]).mana(
        P0,
        ManaType::White,
        3,
    ));
    let s = resolve_top(&cast(&s, P0, &REVERSE_DAMAGE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![bolt]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);
}

fn test_absorber() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-absorber"),
        "Test Absorber",
        "{5}",
        &["Symbiote"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: None,
        to_player: None,
        amount: Default::default(),
        then: Some(Box::new(Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::EventAmount,
        })),
    }))
}

/// Rules 615.1a / 615.5: "if damage would be dealt to [this], prevent that
/// damage and put that many +1/+1 counters on [it]": the additional effect
/// happens right after the prevention, with the damage prevented.
#[test]
fn a_static_prevention_with_an_additional_effect() {
    let s = Scenario::new()
        .permanent(P0, test_absorber())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let absorber = s.find_on_battlefield_named(P0, "Test Absorber").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(absorber)],
        Payment::from_pool(),
    ));
    let o = s.object(absorber).unwrap();
    assert_eq!(o.damage, 0);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 3);
}

/// Rule 615.12: damage that can't be prevented is dealt, but the
/// prevention effect's additional effect still happens.
#[test]
fn an_additional_effect_happens_when_damage_cant_be_prevented() {
    let unpreventable = CardDefinition::enchantment(OracleId::new("test-fury"), "Test Fury", "{0}")
        .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented()));
    let s = Scenario::new()
        .permanent(P0, test_absorber())
        .permanent(P0, unpreventable)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let absorber = s.find_on_battlefield_named(P0, "Test Absorber").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(absorber)],
        Payment::from_pool(),
    ));
    let o = s.object(absorber).unwrap();
    assert_eq!(o.damage, 3);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 3);
}

/// Rule 615.12: "combat damage can't be prevented": Fog Bank's prevention
/// prevents none of the combat damage dealt to it.
#[test]
fn combat_damage_cant_be_prevented() {
    let unpreventable =
        CardDefinition::enchantment(OracleId::new("test-frenzy"), "Test Frenzy", "{0}")
            .with_ability(Ability::Static(
                StaticAbility::combat_damage_cant_be_prevented(),
            ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, unpreventable)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[FOG_BANK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let fog = s.find_on_battlefield(P1, &FOG_BANK).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let s = resolve_top(&block(&s, P1, fog, bear));
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert!(s.object(fog).is_none(), "dealt lethal damage");
    assert!(s.find_in_graveyard(P1, &FOG_BANK).is_some());
}

/// Rule 615.12: "combat damage can't be prevented" leaves noncombat damage
/// preventable (120.2b).
#[test]
fn noncombat_damage_is_still_prevented_when_combat_damage_cant_be() {
    let unpreventable =
        CardDefinition::enchantment(OracleId::new("test-frenzy"), "Test Frenzy", "{0}")
            .with_ability(Ability::Static(
                StaticAbility::combat_damage_cant_be_prevented(),
            ));
    let s = Scenario::new()
        .permanent(P0, test_absorber())
        .permanent(P0, unpreventable)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let absorber = s.find_on_battlefield_named(P0, "Test Absorber").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(absorber)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(absorber).unwrap().damage, 0);
}

/// Rule 615.12: "damage that would be dealt by this creature can't be
/// prevented" covers all its damage, noncombat (120.2b) as well as combat
/// (120.2a); another source's damage is still prevented.
#[test]
fn damage_from_a_source_cant_be_prevented() {
    let malignant = shielder(
        "Test Malignant",
        vec![TargetSpec::any_target()],
        "{0}: This creature deals 2 damage to any target.",
        Effect::damage(2, 0),
    )
    .with_ability(Ability::Static(
        StaticAbility::damage_from_cant_be_prevented(ObjectFilter::attached_self()),
    ));
    let s = Scenario::new()
        .permanent(P0, test_absorber())
        .permanent(P0, malignant.clone())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let absorber = s.find_on_battlefield_named(P0, "Test Absorber").unwrap();
    let me = s.find_on_battlefield_named(P0, "Test Malignant").unwrap();
    let s = use_ability(&s, P0, me, "2 damage", vec![Target::Object(absorber)]);
    assert_eq!(s.object(absorber).unwrap().damage, 2, "noncombat damage");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(absorber)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(absorber).unwrap().damage, 2, "another source's is");

    // Its combat damage to a blocking Fog Bank isn't prevented either.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, malignant)
        .battlefield(P1, &[FOG_BANK])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Malignant").unwrap();
    let fog = s.find_on_battlefield(P1, &FOG_BANK).unwrap();
    let s = resolve_top(&attack(&s, P0, &[me], P1));
    let s = resolve_top(&block(&s, P1, fog, me));
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert!(s.object(fog).is_none(), "combat damage");
}

/// Rule 615.10: "prevent 1 of that damage" applies to each damage event.
#[test]
fn urzas_armor() {
    let (s, _) = bolt_at_p0(Scenario::new().battlefield(P0, &[URZAS_ARMOR]));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18);
}

/// Rules 615.13: Selfless Squire's shield prevents the Bolt, and its other
/// ability triggers on the damage prevented.
#[test]
fn selfless_squire() {
    let (s, _) = bolt_at_p0(Scenario::new().hand(P0, &[SELFLESS_SQUIRE]).mana(
        P0,
        ManaType::White,
        4,
    ));
    let s = cast(&s, P0, &SELFLESS_SQUIRE, vec![], Payment::from_pool());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    let squire = s.find_on_battlefield(P0, &SELFLESS_SQUIRE).unwrap();
    assert_eq!(s.power(squire), Some(4), "three +1/+1 counters");
}

/// Rule 614.9: Pariah redirects damage to the enchanted creature.
#[test]
fn pariah_redirects_damage() {
    let (s, _) = bolt_at_p0(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &PARIAH, P0, &BEAR_CUB),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Rules 116.2c / 615.7: Guardian Angel prevents the next X damage to a
/// player, and until end of turn its controller may pay {1} (a special
/// action, any time they have priority) to prevent 1 more.
#[test]
fn guardian_angel_special_action_prevents_more() {
    let s = Scenario::new()
        .hand(P0, &[GUARDIAN_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GUARDIAN_ANGEL,
        vec![Target::Player(P0)],
        1,
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    assert_eq!(s.special_actions.len(), 1);
    let special = |s: &GameState| {
        apply(
            s,
            GameAction::TakeSpecialAction {
                player: P0,
                index: 0,
                payment: Payment::from_pool().with_pool(vec![0]),
            },
            &ApplyFlags::NONE,
        )
        .unwrap()
    };
    let s = special(&special(&s));
    assert!(s.stack.is_empty(), "no stack");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "1 + 1 + 1 prevented");
}

/// A 5/5 test creature with "{0}: [effect]" (the text is `text`).
fn shielder(name: &str, targets: Vec<TargetSpec>, text: &str, effect: Effect) -> CardDefinition {
    five_five(name).with_ability(Ability::activated(vec![], targets, effect).with_text(text))
}

/// A 5/5 test creature with no abilities.
fn five_five(name: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{0}", &["Beast"], 5, 5)
}

/// The position with P1 active, holding a Lightning Bolt and the mana for it.
fn p1_can_bolt(sc: Scenario) -> GameState {
    sc.active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build()
}

/// P1 casts Lightning Bolt at `target` and passes; P0 has priority.
fn p1_bolts(s: &GameState, target: Target) -> (GameState, ObjectId) {
    let s = cast(s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
    let bolt = s.stack.last().unwrap().source_object();
    (
        apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap(),
        bolt,
    )
}

/// `player` activates `source`'s "{0}" ability (the one whose text contains
/// `text`), and it resolves.
fn use_ability(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: Vec<Target>,
) -> GameState {
    let index = ability_index(s, source, text);
    resolve_top(&activate(s, player, source, index, targets, Payment::default()).unwrap())
}

/// Rules 614.9 / 615.7: "The next 1 damage that would be dealt to this
/// creature this turn is dealt to target creature instead": a redirection
/// shield for part of the damage; the rest is dealt normally.
#[test]
fn a_redirection_shield_redirects_the_next_n_damage() {
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(
                P0,
                shielder(
                    "Inquisitor",
                    vec![TargetSpec::creature()],
                    "redirect",
                    DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                        .next(Amount::Fixed(1))
                        .redirect_to(DamageTo::Target(0))
                        .effect(),
                ),
            )
            .permanent(P1, five_five("Victim")),
    );
    let inquisitor = s.find_on_battlefield_named(P0, "Inquisitor").unwrap();
    let victim = s.find_on_battlefield_named(P1, "Victim").unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(inquisitor));
    let s = use_ability(&s, P0, inquisitor, "redirect", vec![Target::Object(victim)]);
    let s = settle(&s);
    assert_eq!(s.object(inquisitor).unwrap().damage, 2);
    assert_eq!(s.object(victim).unwrap().damage, 1);
    assert!(
        s.continuous_effects.is_empty(),
        "the shield is used up: {:?}",
        s.continuous_effects
    );
}

/// "All damage that would be dealt to you this turn is dealt to this
/// creature instead" for a player; rule 614.9: once that creature has left
/// the battlefield, the redirection does nothing.
#[test]
fn a_redirection_to_a_permanent_that_left_does_nothing() {
    let attendant = || {
        shielder(
            "Attendant",
            vec![],
            "redirect",
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .redirect_to(DamageTo::Each(ObjectFilter::attached_self()))
                .effect(),
        )
    };
    let s = p1_can_bolt(Scenario::new().permanent(P0, attendant()));
    let id = s.find_on_battlefield_named(P0, "Attendant").unwrap();
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = use_ability(&s, P0, id, "redirect", vec![]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(id).unwrap().damage, 3);

    // The attendant is bounced before the Bolt resolves.
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(P0, attendant())
            .hand(P0, &[UNSUMMON])
            .mana(P0, ManaType::Blue, 1),
    );
    let id = s.find_on_battlefield_named(P0, "Attendant").unwrap();
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = use_ability(&s, P0, id, "redirect", vec![]);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
}

/// Rules 614.9 / 615.9: "All combat damage that would be dealt to you by
/// unblocked creatures this turn is dealt to this creature instead": only
/// combat damage from sources that are unblocked creatures.
#[test]
fn combat_damage_from_unblocked_creatures_is_redirected() {
    let guard = || {
        shielder(
            "Royal Guard",
            vec![],
            "redirect",
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .combat()
                .from_sources(ObjectFilter::creature().attacking().unblocked())
                .redirect_to(DamageTo::Each(ObjectFilter::attached_self()))
                .effect(),
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P0, guard())
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let royal = s.find_on_battlefield_named(P0, "Royal Guard").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = use_ability(&s, P0, royal, "redirect", vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(royal).unwrap().damage, 2);

    // Noncombat damage isn't redirected.
    let s = p1_can_bolt(Scenario::new().permanent(P0, guard()));
    let royal = s.find_on_battlefield_named(P0, "Royal Guard").unwrap();
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = use_ability(&s, P0, royal, "redirect", vec![]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.object(royal).unwrap().damage, 0);
}

/// Rule 614.9: a static redirection with a source filter ("as long as this
/// creature is untapped, all damage that would be dealt to you by unblocked
/// creatures is dealt to this creature instead").
#[test]
fn a_static_redirection_from_filtered_sources() {
    let bodyguard = || {
        five_five("Bodyguard").with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().tapped(false),
            },
            StaticAbility::Replace {
                event: ProposedEvent::damage_to_player(
                    Who::You,
                    Some(ObjectFilter::creature().attacking().unblocked()),
                    None,
                ),
                instead: Instead::RedirectTo(ObjectFilter::attached_self()),
            },
        ))
    };
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P0, bodyguard())
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let guard = s.find_on_battlefield_named(P0, "Bodyguard").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(guard).unwrap().damage, 2);

    // A Bolt isn't an unblocked creature.
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P0, bodyguard()));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
}

/// A 1/20 with "all damage that would be dealt to you and other permanents
/// you control is dealt to this creature instead".
fn adamant(name: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{0}", &["Turtle"], 1, 20)
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(Who::You, None, None),
            instead: Instead::RedirectTo(ObjectFilter::attached_self()),
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::in_zone(FilterZone::Any),
                opponents_only: false,
                to_player: None,
                combat: None,
                to: Some(ObjectFilter::permanent().you_control().other()),
            },
            instead: Instead::RedirectTo(ObjectFilter::attached_self()),
        }))
}

/// Rule 614.9: damage that would be dealt to other permanents can be
/// redirected too: a Bolt at our creature, at us, and at the redirecting
/// creature itself all end up on it; the opponent's creature is theirs.
#[test]
fn a_static_redirection_of_damage_to_permanents() {
    let base = || {
        Scenario::new()
            .permanent(P0, adamant("Adamant"))
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
    };
    let s = p1_can_bolt(base());
    let wall = s.find_on_battlefield_named(P0, "Adamant").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(cub));
    let s = settle(&s);
    assert_eq!(s.object(cub).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.object(wall).unwrap().damage, 3);

    let (s, _) = bolt_at_p0(base());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    let wall = s.find_on_battlefield_named(P0, "Adamant").unwrap();
    assert_eq!(s.object(wall).unwrap().damage, 3);

    let s = p1_can_bolt(base());
    let wall = s.find_on_battlefield_named(P0, "Adamant").unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(wall));
    let s = settle(&s);
    assert_eq!(s.object(wall).unwrap().damage, 3, "its own damage stays");

    // An opponent's creature isn't a permanent P0 controls.
    let s = base()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Rule 614.5: two creatures each redirecting damage dealt to other
/// permanents: each effect applies once, so the damage settles on one of
/// them rather than bouncing forever.
#[test]
fn two_redirections_to_each_other_apply_once_each() {
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(P0, adamant("First"))
            .permanent(P0, adamant("Second"))
            .battlefield(P0, &[BEAR_CUB]),
    );
    let first = s.find_on_battlefield_named(P0, "First").unwrap();
    let second = s.find_on_battlefield_named(P0, "Second").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(cub));
    let s = settle(&s);
    let total = s.object(first).unwrap().damage + s.object(second).unwrap().damage;
    assert_eq!(total, 3);
    assert_eq!(s.object(cub).unwrap().damage, 0);
}

/// Rules 609.7 / 615.8: "The next time a source of your choice would deal
/// damage to any target this turn, prevent that damage", on a creature.
#[test]
fn a_chosen_source_shield_on_a_creature() {
    let s = p1_can_bolt(
        Scenario::new().permanent(
            P0,
            shielder(
                "Sanctum",
                vec![TargetSpec::any_target()],
                "prevent",
                DamageShield::to(DamageTo::Target(0))
                    .next_time()
                    .from_chosen_source(ObjectFilter::permanent()),
            ),
        ),
    );
    let sanctum = s.find_on_battlefield_named(P0, "Sanctum").unwrap();
    let (s, bolt) = p1_bolts(&s, Target::Object(sanctum));
    let s = use_ability(&s, P0, sanctum, "prevent", vec![Target::Object(sanctum)]);
    // The Bolt and the Sanctum are both sources: the choice is asked.
    let s = choose(&s, P0, vec![bolt]);
    let s = settle(&s);
    assert_eq!(s.object(sanctum).unwrap().damage, 0);
}

/// "Sacrifice this: it deals 1 damage to any target" on a 5/5, and a
/// creature with "{0}: the next time a source of your choice would deal
/// damage to you this turn, prevent that damage".
fn fanatic_and_sanctum() -> GameState {
    let fanatic = five_five("Fanatic").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("ping"),
    );
    Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            shielder(
                "Sanctum",
                vec![],
                "prevent",
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .next_time()
                    .from_chosen_source(ObjectFilter::creature()),
            ),
        )
        .permanent(P1, fanatic)
        .build()
}

/// Rules 609.7a / 609.7b: a permanent chosen as the source, then sacrificed
/// to activate its ability: its damage, from it as it last existed, is
/// from the chosen source, and it was still a creature then.
#[test]
fn a_chosen_permanent_source_that_left_the_battlefield() {
    let s = fanatic_and_sanctum();
    let sanctum = s.find_on_battlefield_named(P0, "Sanctum").unwrap();
    let fanatic = s.find_on_battlefield_named(P1, "Fanatic").unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = use_ability(&s, P0, sanctum, "prevent", vec![]);
    let s = choose(&s, P0, vec![fanatic]);
    let index = ability_index(&s, fanatic, "ping");
    let s = activate(
        &s,
        P1,
        fanatic,
        index,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 609.7a: a source of your choice may be any object referred to by an
/// object on the stack, even no longer where it was: the creature
/// sacrificed to activate "sacrifice this: it deals 1 damage to any target"
/// (now a card in the graveyard) is a choice, and the shield prevents its
/// damage.
#[test]
fn a_chosen_source_referred_to_by_an_ability_on_the_stack() {
    let s = fanatic_and_sanctum();
    let sanctum = s.find_on_battlefield_named(P0, "Sanctum").unwrap();
    let fanatic = s.find_on_battlefield_named(P1, "Fanatic").unwrap();
    let index = ability_index(&s, fanatic, "ping");
    let s = activate(
        &s,
        P1,
        fanatic,
        index,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let card = s.player(P1).graveyard[0];
    let s = use_ability(&s, P0, sanctum, "prevent", vec![]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("asks for a source: {:?}", s.pending);
    };
    assert!(candidates.contains(&card), "{candidates:?}");
    let s = choose(&s, P0, vec![card]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 400.7c / 609.7a: a creature spell chosen as the source is still it
/// once it's a permanent; so is a copy of one, which becomes a token (608.3f).
#[test]
fn a_chosen_creature_spell_is_the_source_once_it_is_a_permanent() {
    let s = fanatic_and_sanctum();
    let sanctum = s.find_on_battlefield_named(P0, "Sanctum").unwrap();
    let there = s.find_on_battlefield_named(P1, "Fanatic").unwrap();
    let card = (*s.object(there).unwrap().card).clone();
    let twin = CardDefinition::instant(OracleId::new("Twin"), "Twin", "{0}")
        .spell(vec![TargetSpec::creature_spell()], Effect::copy_spell(0));
    let s = Scenario::new()
        .card_in_hand(P1, card)
        .card_in_hand(P1, twin)
        .add_to(&s);
    let play = |s: &GameState, name: &str, targets| {
        let card = s.find_in_hand_named(P1, name).unwrap();
        cast_from(s, P1, card, targets, Payment::default()).unwrap()
    };
    // The next damage `spell`'s permanent would deal P0 is prevented, and
    // another's isn't.
    let check = |s: &GameState, spell: ObjectId| {
        let s = act(s, GameAction::pass(P1));
        let s = use_ability(&s, P0, sanctum, "prevent", vec![]);
        let before = s.battlefield.clone();
        let s = resolve_top(&choose(&s, P0, vec![spell]));
        let new = *s.battlefield.iter().find(|x| !before.contains(x)).unwrap();
        for (fanatic, life) in [(new, 20), (there, 19)] {
            let index = ability_index(&s, fanatic, "ping");
            let t = vec![Target::Player(P0)];
            let s = activate(&s, P1, fanatic, index, t, Payment::default()).unwrap();
            assert_eq!(resolve_top(&s).player(P0).life, life);
        }
    };
    let s = play(&s, "Fanatic", vec![]);
    let spell = spell_at(&s, 0);
    check(&s, spell);
    let s = resolve_top(&play(&s, "Twin", vec![Target::Object(spell)]));
    check(&s, spell_at(&s, 1));
}

/// Rules 608.2d / 615.9: "Prevent all damage that would be dealt to another
/// target creature this turn by sources of the color of your choice": the
/// color is chosen as it resolves and checked as the damage would be dealt.
#[test]
fn prevention_from_sources_of_the_chosen_color() {
    let avacyn = || {
        shielder(
            "Guardian",
            vec![TargetSpec::creature()],
            "prevent",
            Effect::seq(vec![
                Effect::ChooseColor,
                DamageShield::to(DamageTo::Target(0))
                    .from_sources(ObjectFilter::permanent().chosen_color())
                    .effect(),
            ]),
        )
    };
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    for (color, damage) in [(red, 0), (blue, 3)] {
        let s = p1_can_bolt(
            Scenario::new()
                .permanent(P0, avacyn())
                .permanent(P0, five_five("Ward")),
        );
        let guardian = s.find_on_battlefield_named(P0, "Guardian").unwrap();
        let ward = s.find_on_battlefield_named(P0, "Ward").unwrap();
        let (s, _) = p1_bolts(&s, Target::Object(ward));
        let index = ability_index(&s, guardian, "prevent");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                guardian,
                index,
                vec![Target::Object(ward)],
                Payment::default(),
            )
            .unwrap(),
        );
        let s = option(&s, P0, color);
        let s = settle(&s);
        assert_eq!(s.object(ward).unwrap().damage, damage);
    }
}

/// "Prevent all damage that would be dealt to you and permanents you
/// control this turn by sources you don't control. If damage is prevented
/// this way, you may have [this spell] deal that much damage to target
/// creature."
fn test_harm() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-harm"), "Test Harm", "{0}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Several(vec![
            DamageTo::Players(PlayerRef::Controller),
            DamageTo::Each(ObjectFilter::permanent().you_control()),
        ]))
        .from_sources(ObjectFilter::permanent().with(Predicate::Not(Box::new(
            Predicate::Controller(ControllerFilter::You),
        ))))
        .then(Effect::Optional {
            effect: Box::new(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            }),
        })
        .effect(),
    )
}

fn asks_may(s: &GameState, player: PlayerId) -> bool {
    matches!(
        &s.pending,
        Some(Decision::EffectChoice { player: p, choice: EffectChoice::Optional { .. }, .. })
            if *p == player
    )
}

/// Rules 615.5 / 608.2c / 609.3: a prevention shield's follow-up that asks
/// a choice ("you may have it deal that much damage to target creature")
/// is asked right after the damage is prevented, here while another
/// spell (the opponent's Lightning Bolt) resolves; the damage is dealt by
/// the shield's spell to the target chosen as it was cast, and declining
/// deals none.
#[test]
fn a_prevention_follow_up_asks_its_choice_during_another_resolution() {
    for accept in [true, false] {
        let (s, _) = bolt_at_p0(
            Scenario::new()
                .card_in_hand(P0, test_harm())
                .permanent(P1, five_five("Brute")),
        );
        let brute = s.find_on_battlefield_named(P1, "Brute").unwrap();
        let harm = s.find_in_hand_named(P0, "Test Harm").unwrap();
        let s = cast_from(
            &s,
            P0,
            harm,
            vec![Target::Object(brute)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.stack.len(), 1, "the Bolt is left");
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, 20, "the Bolt's damage is prevented");
        assert!(asks_may(&s, P0), "asked: {:?}", s.pending);
        let s = option(&s, P0, usize::from(accept));
        let s = settle(&s);
        assert_eq!(s.object(brute).unwrap().damage, if accept { 3 } else { 0 });
        assert!(s.stack.is_empty() && s.pending.is_none());
    }
}

/// Rules 615.5 / 510.2: the follow-up's choice comes right after combat
/// damage is dealt too, before the active player gets priority (510.3).
#[test]
fn a_prevention_follow_up_asks_its_choice_after_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, test_harm())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, five_five("Brute"))
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let brute = s.find_on_battlefield_named(P1, "Brute").unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let harm = s.find_in_hand_named(P0, "Test Harm").unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast_from(
        &s,
        P0,
        harm,
        vec![Target::Object(brute)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| asks_may(s, P0) || s.turn.step == Step::EndOfCombat);
    assert!(
        asks_may(&s, P0),
        "asked after combat damage: {:?}",
        s.pending
    );
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert_eq!(s.player(P0).life, 20);
    let s = option(&s, P0, 1);
    assert_eq!(s.object(brute).unwrap().damage, 2);
    assert_eq!(s.priority, Some(P1), "then the active player gets priority");
}

/// Rules 615.7 / 615.5: "Prevent the next X damage that would be dealt to
/// you this turn. If damage is prevented this way, this creature deals that
/// much damage to target player": the follow-up counts what the shield
/// prevented.
#[test]
fn an_n_damage_shield_with_a_follow_up() {
    let archon = five_five("Archon").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
            vec![TargetSpec::player()],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next(Amount::X)
                .then(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                })
                .effect(),
        )
        .with_text("prevent"),
    );
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(P0, archon)
            .mana(P0, ManaType::Colorless, 2),
    );
    let archon = s.find_on_battlefield_named(P0, "Archon").unwrap();
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let index = ability_index(&s, archon, "prevent");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            archon,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 18, "the archon dealt the 2 prevented");
}

/// Rules 615.5 / 120.4: a follow-up that deals damage does so once all the
/// damage dealt at the same time is modified, so what the players chose about
/// the rest of that damage still holds.
#[test]
fn rule_615_5_a_follow_up_leaves_the_other_choices_about_the_damage() {
    let quake = CardDefinition::sorcery(OracleId::new("test-quake"), "Test Quake", "{0}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachPlayer),
            amount: Amount::Fixed(2),
        },
    );
    let eye = shielder(
        "Eye",
        vec![TargetSpec::player()],
        "reflect",
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .next(Amount::Fixed(1))
            .then(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            })
            .effect(),
    );
    let s = Scenario::new()
        .permanent(P0, test_alchemist())
        .permanent(P0, eye)
        .card_in_hand(P0, quake)
        .build();
    let eye = s.find_on_battlefield_named(P0, "Eye").unwrap();
    let quake = s.find_in_hand_named(P0, "Test Quake").unwrap();
    let s = use_ability(&s, P0, eye, "reflect", vec![Target::Player(P1)]);
    let s = cast_from(&s, P0, quake, vec![], Payment::from_pool()).unwrap();
    let mut s = resolve_top(&s);
    // 1 of the 2 damage to each player is prevented; the Eye's isn't.
    for prevent in [1, 1, 0] {
        assert!(
            matches!(s.pending, Some(Decision::OptionalPreventionChoice { .. })),
            "asked: {:?}",
            s.pending
        );
        s = option(&s, P0, prevent);
    }
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// Rule 614.1a: "The next time a source of your choice would deal damage to
/// you this turn, instead that source deals that much damage to you and [this]
/// deals that much damage to that source's controller": the effect is about
/// the damage's source.
#[test]
fn damage_dealt_anyway_with_a_follow_up_about_the_source() {
    let eye = shielder(
        "Eye",
        vec![],
        "reflect",
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .next_time()
            .dealt_anyway()
            .then(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            })
            .from_chosen_source(ObjectFilter::permanent()),
    );
    let s = p1_can_bolt(Scenario::new().permanent(P0, eye));
    let eye = s.find_on_battlefield_named(P0, "Eye").unwrap();
    let (s, bolt) = p1_bolts(&s, Target::Player(P0));
    let s = use_ability(&s, P0, eye, "reflect", vec![]);
    let s = choose(&s, P0, vec![bolt]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 17);
}

/// Rules 601.2d / 615.7: "Prevent the next 5 damage that would be dealt
/// this turn to any number of targets, divided as you choose": a shield
/// for each target with its share.
#[test]
fn divided_prevention_gives_each_target_its_share() {
    let remedy = CardDefinition::instant(OracleId::new("test-remedy"), "Test Remedy", "{0}").spell(
        vec![TargetSpec::any_target().divided(5).up_to(Amount::Fixed(5))],
        DamageShield::to(DamageTo::EachTarget)
            .next(Amount::Listings)
            .effect(),
    );
    let s = p1_can_bolt(
        Scenario::new()
            .card_in_hand(P0, remedy)
            .permanent(P0, five_five("Ward")),
    );
    let ward = s.find_on_battlefield_named(P0, "Ward").unwrap();
    let remedy = s.player(P0).hand[0];
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, remedy)
            .targets(vec![
                Target::Player(P0),
                Target::Player(P0),
                Target::Object(ward),
                Target::Object(ward),
                Target::Object(ward),
            ])
            .build(),
    ));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19, "2 of the Bolt's 3 prevented");
    let shield = s.continuous_effects.iter().find_map(|e| match &e.kind {
        ContinuousEffectKind::PreventionShield(sh) if sh.objects == vec![ward] => sh.amount,
        _ => None,
    });
    assert_eq!(shield, Some(3), "the Ward's own shield is untouched");
}

/// Rule 615.7: "This deals 2 damage to that player. Prevent X of that
/// damage": a shield on a player who isn't a target, for this source only.
#[test]
fn an_n_damage_shield_on_an_untargeted_player() {
    let leak = shielder(
        "Leak",
        vec![],
        "leak",
        Effect::seq(vec![
            DamageShield::to(DamageTo::Players(PlayerRef::EachOpponent))
                .next(Amount::Fixed(1))
                .from(Objects::This)
                .effect(),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(2),
            },
        ]),
    );
    let s = Scenario::new().permanent(P0, leak).build();
    let leak = s.find_on_battlefield_named(P0, "Leak").unwrap();
    let s = use_ability(&s, P0, leak, "leak", vec![]);
    assert_eq!(s.player(P1).life, 19);
}

/// Rules 615.1a / 615.8: "The next time an unblocked creature of your choice
/// would deal combat damage to you this turn, prevent all but 1 of that
/// damage".
#[test]
fn prevent_all_but_one_of_the_next_combat_damage() {
    let field = shielder(
        "Forcefield",
        vec![],
        "prevent",
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .next_time()
            .combat()
            .all_but(1)
            .from_chosen_source(ObjectFilter::creature().attacking().unblocked()),
    );
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P0, field)
        .permanent(P1, five_five("Brute"))
        .build();
    let field = s.find_on_battlefield_named(P0, "Forcefield").unwrap();
    let brute = s.find_on_battlefield_named(P1, "Brute").unwrap();
    let s = attack(&s, P1, &[brute], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let s = use_ability(&s, P0, field, "prevent", vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 19);
}

/// A test enchantment with these static abilities.
fn statics(name: &str, abilities: Vec<StaticAbility>) -> CardDefinition {
    abilities.into_iter().fold(
        CardDefinition::enchantment(OracleId::new(name), name, "{0}"),
        |c, a| c.with_ability(Ability::Static(a)),
    )
}

/// Rules 615.1a / 615.10: "If a source would deal damage to you or a
/// planeswalker you control, prevent all but 1 of that damage."
#[test]
fn static_prevent_all_but_one() {
    let emblem = statics(
        "Steadfast",
        vec![StaticAbility::Prevent {
            combat: None,
            to: Some(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .you_control(),
            ),
            to_player: Some(Who::You),
            from: None,
            amount: PreventionAmount::AllBut(1),
            then: None,
        }],
    );
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P0, emblem));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19);
}

/// Rule 615.10: "If a source an opponent controls would deal damage to you,
/// prevent 1 of that damage": a source filter on a player's prevention.
#[test]
fn static_prevent_some_from_filtered_sources() {
    let seraph = || {
        statics(
            "Seraph",
            vec![StaticAbility::Prevent {
                combat: None,
                to: None,
                to_player: Some(Who::You),
                from: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
                amount: PreventionAmount::N(Amount::Fixed(1)),
                then: None,
            }],
        )
    };
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P0, seraph()));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18);

    // P0's own Bolt isn't from a source an opponent controls.
    let s = Scenario::new()
        .permanent(P0, seraph())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
}

/// Rules 615.1a / 615.5: "If a source would deal damage to you, prevent
/// that damage and put an incarnation counter on this enchantment."
#[test]
fn static_prevention_to_you_with_a_follow_up() {
    let lives = statics(
        "Lives",
        vec![StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: None,
            amount: PreventionAmount::All,
            then: Some(Box::new(Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::Named("incarnation".into()),
                count: Amount::Fixed(1),
            })),
        }],
    );
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P0, lives));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    let lives = s.find_on_battlefield_named(P0, "Lives").unwrap();
    assert_eq!(
        s.object(lives)
            .unwrap()
            .counter(&CounterKind::Named("incarnation".into())),
        1
    );
}

/// Rule 615.10: "If a source would deal damage to equipped creature,
/// prevent X of that damage, where X is the number of creatures you
/// control": the amount is computed as the damage would be dealt.
#[test]
fn static_prevention_of_a_computed_amount() {
    let shield = statics(
        "Avatar Shield",
        vec![StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::creature().you_control()),
            to_player: None,
            from: None,
            amount: PreventionAmount::N(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().you_control()),
                what: Aggregate::Count,
            }),
            then: None,
        }],
    );
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(P0, shield)
            .permanent(P0, five_five("Ward"))
            .battlefield(P0, &[BEAR_CUB]),
    );
    let ward = s.find_on_battlefield_named(P0, "Ward").unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(ward));
    let s = settle(&s);
    assert_eq!(
        s.object(ward).unwrap().damage,
        1,
        "2 creatures: 2 prevented"
    );
}

/// Rule 615.1a: "For each 1 damage that would be dealt to this creature, if
/// it has a +1/+1 counter on it, remove a +1/+1 counter from it and prevent
/// that 1 damage."
#[test]
fn prevention_that_removes_counters() {
    let hydra = CardDefinition::creature(OracleId::new("Hydra"), "Hydra", "{0}", &["Hydra"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: PreventionAmount::OnePerCounter(CounterKind::PlusOnePlusOne),
            then: None,
        }));
    let s = p1_can_bolt(Scenario::new().permanent(P0, hydra).counters(
        P0,
        &OracleId::new("Hydra"),
        CounterKind::PlusOnePlusOne,
        5,
    ));
    let id = s.find_on_battlefield_named(P0, "Hydra").unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(id));
    let s = settle(&s);
    let hydra = s.object(id).unwrap();
    assert_eq!(hydra.damage, 0);
    assert_eq!(hydra.counter(&CounterKind::PlusOnePlusOne), 2);
}

/// Rule 615.12: when the damage can't be prevented, "remove a +1/+1 counter
/// from it and prevent that 1 damage" prevents none of it but still removes
/// a counter for each 1 damage (Rock Hydra's ruling).
#[test]
fn counters_are_removed_when_damage_cant_be_prevented() {
    let hydra = CardDefinition::creature(OracleId::new("Hydra"), "Hydra", "{0}", &["Hydra"], 0, 4)
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: PreventionAmount::OnePerCounter(CounterKind::PlusOnePlusOne),
            then: None,
        }));
    let unpreventable = CardDefinition::enchantment(OracleId::new("test-fury"), "Test Fury", "{0}")
        .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented()));
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(P0, hydra)
            .permanent(P0, unpreventable)
            .counters(P0, &OracleId::new("Hydra"), CounterKind::PlusOnePlusOne, 5),
    );
    let id = s.find_on_battlefield_named(P0, "Hydra").unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(id));
    let s = settle(&s);
    let hydra = s.object(id).unwrap();
    assert_eq!(hydra.damage, 3);
    assert_eq!(hydra.counter(&CounterKind::PlusOnePlusOne), 2);
}

/// Rule 120.2a: "prevent all combat damage [it] would deal this turn" leaves
/// its noncombat damage alone.
#[test]
fn combat_only_prevention_of_damage_dealt_by_a_creature() {
    let pinger = five_five("Pinger")
        .with_ability(
            Ability::activated(
                vec![],
                vec![TargetSpec::creature()],
                DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            )
            .with_text("fog"),
        )
        .with_ability(
            Ability::activated(
                vec![],
                vec![TargetSpec::player()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("ping"),
        );
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .permanent(P0, pinger)
        .build();
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    let s = use_ability(&s, P0, pinger, "fog", vec![Target::Object(pinger)]);
    let s = use_ability(&s, P0, pinger, "ping", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19, "noncombat damage is dealt");
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = attack(&s, P0, &[pinger], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 19, "its combat damage is prevented");
}

/// Rules 615.12 / 120.2a: "combat damage that would be dealt by creatures
/// you control can't be prevented": your creature's combat damage gets
/// through Fog Bank's prevention, an opponent's creature's doesn't.
#[test]
fn combat_damage_from_your_creatures_cant_be_prevented() {
    let unpreventable =
        CardDefinition::enchantment(OracleId::new("test-beastly"), "Test Beastly", "{0}")
            .with_ability(Ability::Static(
                StaticAbility::combat_damage_from_cant_be_prevented(
                    ObjectFilter::creature().you_control(),
                ),
            ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, unpreventable.clone())
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[FOG_BANK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let fog = s.find_on_battlefield(P1, &FOG_BANK).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let s = resolve_top(&block(&s, P1, fog, bear));
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert!(
        s.object(fog).is_none(),
        "your creature's damage isn't prevented"
    );

    // An opponent's creature attacks; its damage to the blocking Fog Bank
    // is prevented.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P0, unpreventable)
        .battlefield(P0, &[FOG_BANK])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let fog = s.find_on_battlefield(P0, &FOG_BANK).unwrap();
    let s = resolve_top(&attack(&s, P1, &[bear], P0));
    let s = resolve_top(&block(&s, P0, fog, bear));
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert_eq!(
        s.object(fog).unwrap().damage,
        0,
        "an opponent's is prevented"
    );
}

/// Rules 615.5 / 510.2: "if damage would be dealt to this creature, prevent
/// that damage and [effect]" applies once to all the damage dealt to it at
/// the same time: Oathsworn Knight blocked by two creatures loses one
/// counter, and the damage of both is prevented.
#[test]
fn a_prevention_with_an_extra_effect_applies_once_to_simultaneous_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OATHSWORN_KNIGHT])
        .counters(P0, &OATHSWORN_KNIGHT, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let knight = s.find_on_battlefield(P0, &OATHSWORN_KNIGHT).unwrap();
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P0, &[knight], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = bears
        .iter()
        .map(|b| BlockDeclaration {
            blocker: *b,
            attacker: knight,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let k = s.object(knight).expect("the Knight survives");
    assert_eq!(
        k.counter(&CounterKind::PlusOnePlusOne),
        1,
        "one counter removed"
    );
    assert_eq!(k.damage, 0, "all of the damage prevented");
}

/// Rules 615.5 / 510.2: "if a source would deal damage to you, prevent that
/// damage and [effect]" applies to each source's damage: Nine Lives gets a
/// counter for each of two attackers.
#[test]
fn a_prevention_for_each_source_applies_to_each_source() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NINE_LIVES])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P1, &bears, P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let lives = s.find_on_battlefield(P0, &NINE_LIVES).unwrap();
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(
        s.object(lives)
            .unwrap()
            .counter(&CounterKind::Named("incarnation".into())),
        2
    );
}

fn bear(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(name),
        name,
        "{0}",
        &["Bear"],
        power,
        toughness,
    )
}

/// "The next 2 damage that would be dealt to you and/or permanents you
/// control this turn is dealt to any target instead" (a Harm's Way with
/// no source of choice), P1's, cast in response to P0's "2 damage to each
/// creature and each player"; P1 has two 2/2s. Returns the position with
/// the quake about to deal its damage, and the two creatures.
fn quake_into_a_redirection() -> (GameState, ObjectId, ObjectId) {
    let quake = CardDefinition::sorcery(OracleId::new("test-quake"), "Test Quake", "{0}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature()),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::Fixed(2),
        },
    );
    let way = CardDefinition::instant(OracleId::new("test-way"), "Test Way", "{0}").spell(
        vec![TargetSpec::any_target()],
        DamageShield::to(DamageTo::Several(vec![
            DamageTo::Players(PlayerRef::Controller),
            DamageTo::Each(ObjectFilter::permanent().you_control()),
        ]))
        .next(Amount::Fixed(2))
        .redirect_to(DamageTo::Target(0))
        .effect(),
    );
    let s = Scenario::new()
        .card_in_hand(P0, quake)
        .card_in_hand(P1, way)
        .permanent(P1, bear("Bear A", 2, 2))
        .permanent(P1, bear("Bear B", 2, 2))
        .build();
    let a = s.find_on_battlefield_named(P1, "Bear A").unwrap();
    let b = s.find_on_battlefield_named(P1, "Bear B").unwrap();
    let quake = s.find_in_hand_named(P0, "Test Quake").unwrap();
    let s = cast_from(&s, P0, quake, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let way = s.find_in_hand_named(P1, "Test Way").unwrap();
    let s = cast_from(&s, P1, way, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    (s, a, b)
}

/// Rules 615.7 / 614.9: one source dealing damage to several things a
/// "next 2 damage" redirection shield covers at once: the protected player
/// chooses which 2 of it is redirected, among the recipients (players
/// included), 1 to each of two if they like (Harm's Way's ruling).
#[test]
fn a_redirection_shield_over_several_recipients_is_divided_by_its_player() {
    let (s, a, b) = quake_into_a_redirection();
    let Some(Decision::ShieldRecipientChoice {
        player,
        recipients,
        amount,
        ..
    }) = s.pending.clone()
    else {
        panic!("P1 chooses which damage is redirected: {:?}", s.pending);
    };
    assert_eq!((player, amount), (P1, 2));
    assert_eq!(recipients.len(), 3);
    for r in [Target::Player(P1), Target::Object(a), Target::Object(b)] {
        assert!(recipients.contains(&(r, 2)), "{r:?} in {recipients:?}");
    }
    let choose = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P1,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    // Not 2 in all, not a recipient, more than it's dealt.
    assert!(choose(vec![Target::Object(a)]).is_err());
    assert!(choose(vec![Target::Player(P0), Target::Object(a)]).is_err());
    assert!(choose(vec![Target::Object(a); 3]).is_err());
    let all_from_a = choose(vec![Target::Object(a), Target::Object(a)]).unwrap();
    assert!(all_from_a.pending.is_none());
    assert!(all_from_a.object(a).is_some_and(|o| o.damage == 0));
    assert!(all_from_a.object(b).is_none(), "Bear B was dealt 2");
    assert_eq!(all_from_a.player(P1).life, 18);
    assert_eq!(
        all_from_a.player(P0).life,
        16,
        "2 of its own and 2 redirected"
    );
    let split = choose(vec![Target::Object(a), Target::Object(b)]).unwrap();
    assert_eq!(split.object(a).map(|o| o.damage), Some(1));
    assert_eq!(split.object(b).map(|o| o.damage), Some(1));
    assert_eq!(split.player(P0).life, 16);
    let me = choose(vec![Target::Player(P1), Target::Player(P1)]).unwrap();
    assert_eq!(me.player(P1).life, 20);
    assert!(me.object(a).is_none() && me.object(b).is_none());
}

/// Rules 615.7 / 614.9: two sources dealing damage at once to the player a
/// "next 1 damage" redirection shield protects: the player chooses whose
/// damage is redirected (the deathtouch damage kills the creature it's
/// redirected to, the other doesn't).
#[test]
fn a_redirection_shield_over_several_sources_is_divided_by_its_player() {
    let volley = CardDefinition::sorcery(OracleId::new("test-volley"), "Test Volley", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::DealDamage {
            from: Objects::Matching(ObjectFilter::creature().you_control()),
            to: DamageTo::Target(0),
            amount: Amount::Fixed(1),
        },
    );
    let mirror = CardDefinition::instant(OracleId::new("test-mirror"), "Test Mirror", "{0}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .next(Amount::Fixed(1))
            .redirect_to(DamageTo::Target(0))
            .effect(),
    );
    let s = Scenario::new()
        .card_in_hand(P0, volley)
        .card_in_hand(P1, mirror)
        .permanent(P0, bear("Bear", 2, 2))
        .permanent(
            P0,
            bear("Toucher", 1, 1).with_keywords(&[Keyword::Deathtouch]),
        )
        .permanent(P1, five_five("Wall"))
        .build();
    let bear = s.find_on_battlefield_named(P0, "Bear").unwrap();
    let toucher = s.find_on_battlefield_named(P0, "Toucher").unwrap();
    let wall = s.find_on_battlefield_named(P1, "Wall").unwrap();
    let volley = s.find_in_hand_named(P0, "Test Volley").unwrap();
    let s = cast_from(
        &s,
        P0,
        volley,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let mirror = s.find_in_hand_named(P1, "Test Mirror").unwrap();
    let s = cast_from(
        &s,
        P1,
        mirror,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    let Some(Decision::PreventionShieldChoice {
        player,
        sources,
        amount,
        ..
    }) = s.pending.clone()
    else {
        panic!("P1 chooses which damage is redirected: {:?}", s.pending);
    };
    assert_eq!((player, amount), (P1, 1));
    assert!(sources.contains(&(bear, 1)) && sources.contains(&(toucher, 1)));
    let choose = |objects: Vec<ObjectId>| {
        act(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects,
            },
        )
    };
    let deadly = choose(vec![toucher]);
    assert!(deadly.object(wall).is_none(), "the deathtouch damage");
    assert_eq!(deadly.player(P1).life, 19);
    let mild = choose(vec![bear]);
    assert_eq!(mild.object(wall).map(|o| o.damage), Some(1));
    assert_eq!(mild.player(P1).life, 19);
}

/// Rules 615.8 / 120.3: "The next time that creature would deal damage this
/// turn, prevent that damage": its damage to anything, a creature that
/// entered after the shield was made included; only the next time.
#[test]
fn rule_615_8_the_next_time_a_creature_would_deal_damage_to_anything() {
    let pinger = five_five("Pinger").with_ability(
        Ability::activated(
            vec![],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("ping"),
    );
    let s = Scenario::new()
        .permanent(
            P0,
            shielder(
                "Reflection",
                vec![TargetSpec::creature()],
                "shield",
                DamageShield::dealt_by(Objects::Target(0))
                    .next_time()
                    .effect(),
            ),
        )
        .permanent(P0, pinger)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let reflection = s.find_on_battlefield_named(P0, "Reflection").unwrap();
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    let s = use_ability(&s, P0, reflection, "shield", vec![Target::Object(pinger)]);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(&s, P0, pinger, "ping", vec![Target::Object(bears)]);
    assert_eq!(s.object(bears).unwrap().damage, 0, "prevented");
    let s = use_ability(&s, P0, pinger, "ping", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19, "only the next time");
}

/// Rules 113.7a / 609.7a: a shield from the damage a permanent would deal to
/// anything, or to whatever creatures there are, still applies to the damage
/// of an ability of it on the stack once it has left the battlefield.
#[test]
fn a_shield_from_a_sources_damage_outlasts_its_leaving() {
    let fanatic = five_five("Fanatic").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("ping"),
    );
    for (shield, prevented_on_player) in [
        (DamageShield::dealt_by(Objects::Target(0)), true),
        (
            DamageShield::to(DamageTo::Each(ObjectFilter::creature())).from(Objects::Target(0)),
            false,
        ),
    ] {
        let s = Scenario::new()
            .permanent(
                P0,
                shielder(
                    "Ward",
                    vec![TargetSpec::creature()],
                    "shield",
                    shield.effect(),
                ),
            )
            .permanent(P0, fanatic.clone())
            .build();
        let ward = s.find_on_battlefield_named(P0, "Ward").unwrap();
        let fanatic = s.find_on_battlefield_named(P0, "Fanatic").unwrap();
        let s = use_ability(&s, P0, ward, "shield", vec![Target::Object(fanatic)]);
        let hurt = use_ability(&s, P0, fanatic, "ping", vec![Target::Object(ward)]);
        assert_eq!(hurt.object(ward).unwrap().damage, 0);
        let hurt = use_ability(&s, P0, fanatic, "ping", vec![Target::Player(P1)]);
        assert_eq!(
            hurt.player(P1).life,
            if prevented_on_player { 20 } else { 19 }
        );
    }
}

/// Rules 611.2c / 615.11: "prevent all damage that would be dealt to
/// creatures this turn" changes no characteristics, so it protects a
/// creature that enters after it resolves; "the next 2 damage that would be
/// dealt to each creature this turn" is a shield for each creature there as
/// it resolves, so the newcomer has none; one shield shared by them all
/// covers it.
#[test]
fn rule_611_2c_prevent_all_damage_to_creatures_covers_one_that_enters_later() {
    let all = CardDefinition::instant(OracleId::new("test-haven"), "Test Haven", "{0}").spell(
        vec![],
        DamageShield::to(DamageTo::Each(ObjectFilter::creature())).effect(),
    );
    let next_two = CardDefinition::instant(OracleId::new("test-ward-off"), "Test Ward Off", "{0}")
        .spell(
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::creature()))
                .next(Amount::Fixed(2))
                .effect(),
        );
    // One shield shared by them all ("the next 2 damage that would be dealt
    // to permanents you control") isn't a shield each (615.11): 611.2c.
    let shared =
        CardDefinition::instant(OracleId::new("test-shared-ward"), "Test Shared Ward", "{0}")
            .spell(
                vec![],
                DamageShield::to(DamageTo::Several(vec![DamageTo::Each(
                    ObjectFilter::permanent().you_control(),
                )]))
                .next(Amount::Fixed(2))
                .effect(),
            );
    for (shield, prevented) in [(all, true), (next_two, false), (shared, true)] {
        let name = shield.name.clone();
        let s = Scenario::new()
            .card_in_hand(P0, shield)
            .hand(P0, &[GRIZZLY_BEARS, SHOCK])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Red, 1)
            .build();
        let card = s.find_in_hand_named(P0, &name).unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let shock = s.find_in_hand(P0, &SHOCK).unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                P0,
                shock,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(
            s.object(bears).is_some(),
            prevented,
            "{name}: the Bears {}",
            if prevented { "survive" } else { "die" }
        );
    }
}

/// Rules 615.1a / 107.1a: "If a source would deal damage to you or a
/// permanent you control, prevent half that damage, rounded up" (Gisela,
/// Blade of Goldnight): of each damage event, half rounded up is prevented
/// (3 damage: 2 prevented, 1 dealt).
#[test]
fn rule_615_1a_prevent_half_that_damage_rounded_up() {
    let gisela = || {
        statics(
            "Halver",
            vec![StaticAbility::Prevent {
                combat: None,
                to: Some(ObjectFilter::permanent().you_control()),
                to_player: Some(Who::You),
                from: None,
                amount: PreventionAmount::HalfRoundedUp,
                then: None,
            }],
        )
    };
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P0, gisela()));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19, "3 damage, 2 prevented");
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(P0, gisela())
            .permanent(P0, five_five("Ward")),
    );
    let ward = s.find_on_battlefield_named(P0, "Ward").unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(ward));
    let s = settle(&s);
    assert_eq!(s.object(ward).unwrap().damage, 1);
}

/// Rules 608.2h / 611.2c / 615.1a: "prevent all combat damage that would be
/// dealt by creatures other than target creature this turn", given to the
/// player as it resolves: "target creature" is the creature chosen, fixed as
/// the effect begins (so its damage isn't prevented), and the effect covers
/// creatures that arrive later too.
#[test]
fn rule_608_2h_a_granted_prevention_names_the_spells_target_as_it_resolved() {
    let presence = CardDefinition::instant(OracleId::new("test-presence"), "Presence", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: Some(ObjectFilter::creature().other_than_target(0)),
                amount: Default::default(),
                then: None,
            })]),
        );
    let chosen = CardDefinition::creature(OracleId::new("test-chosen"), "Chosen", "{0}", &[], 2, 2);
    let other = CardDefinition::creature(OracleId::new("test-other"), "Other", "{0}", &[], 3, 3);
    let late = CardDefinition::creature(OracleId::new("test-late"), "Late", "{0}", &[], 4, 4)
        .with_keywords(&[Keyword::Haste]);
    let s = Scenario::new()
        .permanent(P0, chosen)
        .permanent(P0, other)
        .card_in_hand(P0, presence)
        .card_in_hand(P0, late)
        .build();
    let chosen = s
        .find_on_battlefield(P0, &OracleId::new("test-chosen"))
        .unwrap();
    let other = s
        .find_on_battlefield(P0, &OracleId::new("test-other"))
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-presence"),
        vec![Target::Object(chosen)],
        Payment::default(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-late"),
        vec![],
        Payment::default(),
    ));
    let late = s
        .find_on_battlefield(P0, &OracleId::new("test-late"))
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[chosen, other, late], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 18, "only the target's 2 damage is dealt");
}

/// Rule 615.12: "the damage can't be prevented" (Volcano Hellion) covers
/// the damage this ability deals as it resolves, not damage its source
/// deals later by another ability.
#[test]
fn rule_615_12_the_damage_of_one_resolution_cant_be_prevented() {
    let ward = CardDefinition::creature(
        OracleId::new("test-warded"),
        "Test Warded",
        "{0}",
        &[],
        1,
        9,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: None,
    }));
    let zero = || Cost::Mana(ManaCost::parse("{0}").unwrap());
    let hellion = CardDefinition::artifact(OracleId::new("test-searer"), "Test Searer", "{0}")
        .with_ability(
            Ability::activated(
                vec![zero()],
                vec![TargetSpec::creature()],
                Effect::seq(vec![Effect::DamageCantBePrevented, Effect::damage(2, 0)]),
            )
            .with_text(
                "{0}: This deals 2 damage to target creature. The damage can't be prevented.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![zero()],
                vec![TargetSpec::creature()],
                Effect::damage(3, 0),
            )
            .with_text("{0}: This deals 3 damage to target creature."),
        );
    let s = Scenario::new()
        .permanent(P0, hellion)
        .permanent(P1, ward)
        .build();
    let searer = s.find_on_battlefield_named(P0, "Test Searer").unwrap();
    let warded = s.find_on_battlefield_named(P1, "Test Warded").unwrap();
    let sear = ability_index(&s, searer, "{0}: This deals 2");
    let plain = ability_index(&s, searer, "{0}: This deals 3");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            searer,
            sear,
            vec![Target::Object(warded)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(warded).unwrap().damage, 2, "not prevented");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            searer,
            plain,
            vec![Target::Object(warded)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(warded).unwrap().damage,
        2,
        "the later damage is prevented"
    );
}

/// Rule 615.5: a prevention effect's additional effect names the permanent the
/// damage would have been dealt to ("if damage would be dealt to another
/// creature you control, prevent that damage. Put a +1/+1 counter on that
/// creature for each 1 damage prevented this way", Vigor): with no `from`, the
/// damaged object is `Objects::Triggering`.
#[test]
fn rule_615_5_the_additional_effect_names_the_damaged_permanent() {
    let vigor = CardDefinition::creature(
        OracleId::new("test-vigor"),
        "Test Vigor",
        "{6}",
        &["Elemental"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::creature().you_control().other()),
        from: None,
        to_player: None,
        amount: Default::default(),
        then: Some(Box::new(Effect::PutCounters {
            on: Objects::Triggering,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::PreventedThisWay,
        })),
    }));
    let s = Scenario::new()
        .permanent(P0, vigor)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vigor = s.find_on_battlefield_named(P0, "Test Vigor").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let o = s.object(bears).unwrap();
    assert_eq!(o.damage, 0);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 3);
    assert_eq!(
        s.object(vigor)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// "{0}: The next time damage would be dealt to target creature this turn,
/// destroy that creature instead."
fn test_cultist() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-cultist"), "Test Cultist", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::object(ObjectFilter::creature())],
            DamageShield::to(DamageTo::Target(0))
                .next_time()
                .replaced_by(Effect::Destroy(Objects::Target(0)))
                .effect(),
        )
        .with_text("kill-suit"),
    )
}

/// The Cultist's shield on Grizzly Bears, then P0's Lightning Bolt at them.
fn bolt_the_marked_bears(sc: Scenario) -> (GameState, ObjectId) {
    let s = sc
        .permanent(P0, test_cultist())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cultist = s.find_on_battlefield_named(P0, "Test Cultist").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cultist,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    (s, bears)
}

/// Rule 614.1a: "the next time damage would be dealt to [it], destroy
/// that creature instead": a replacement, not prevention (Kill-Suit
/// Cultist ruling): the damage isn't dealt and the creature is destroyed.
#[test]
fn rule_614_1a_damage_replaced_by_an_effect() {
    let (s, bears) = bolt_the_marked_bears(Scenario::new());
    assert!(s.object(bears).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::DamageDealt { .. })),
        "no damage is dealt"
    );
}

/// Rules 614.1a / 615.12: damage that can't be prevented can still be
/// replaced: the creature is destroyed instead all the same.
#[test]
fn rule_614_1a_unpreventable_damage_is_still_replaced() {
    let unpreventable = CardDefinition::enchantment(OracleId::new("test-fury"), "Test Fury", "{0}")
        .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented()));
    let (s, bears) = bolt_the_marked_bears(Scenario::new().permanent(P0, unpreventable));
    assert!(s.object(bears).is_none());
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::DamageDealt { .. })),
        "no damage is dealt"
    );
}

/// Rules 609.7c / 615.10: "if a spell would deal damage to a permanent or
/// player, prevent 1 damage that spell would deal": a source that's a
/// spell (resolving), not a permanent's ability.
#[test]
fn rule_615_10_prevent_damage_dealt_by_a_spell() {
    let pegasus = CardDefinition::creature(
        OracleId::new("test-pegasus"),
        "Test Pegasus",
        "{0}",
        &["Pegasus"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        from: Some(ObjectFilter::spell()),
        to_player: None,
        amount: PreventionAmount::N(Amount::Fixed(1)),
        then: None,
    }));
    let pinger = CardDefinition::creature(
        OracleId::new("test-pinger"),
        "Test Pinger",
        "{0}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("ping"),
    );
    let s = Scenario::new()
        .permanent(P1, pegasus)
        .permanent(P0, pinger)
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
    assert_eq!(s.player(P1).life, 18, "a spell: 1 prevented");
    let pinger = s.find_on_battlefield_named(P0, "Test Pinger").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pinger,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 16, "an ability: not prevented");
}

/// "If a creature would deal combat damage to you and/or one or more
/// creatures you control, prevent X of that damage" (a Cover of Winter
/// with X fixed).
fn test_cover(x: i32) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-cover"), "Test Cover", "{0}").with_ability(
        Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: Some(ObjectFilter::creature().you_control()),
            to_player: Some(Who::You),
            from: Some(ObjectFilter::creature()),
            amount: PreventionAmount::NPerSource(Amount::Fixed(x)),
            then: None,
        }),
    )
}

/// Rule 615.10: "prevent X of that damage" counting each creature's
/// combat damage to you and your creatures together prevents X of each
/// creature's damage (Cover of Winter's ruling: X = 2, an unblocked 1/1
/// and an unblocked 4/4: all of the 1/1's and 2 of the 4/4's are
/// prevented, so 2 is dealt); one recipient each, so nothing is asked.
#[test]
fn rule_615_10_n_of_each_sources_damage_together() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, test_cover(2))
        .permanent(P0, bear("Small", 1, 1))
        .permanent(P0, bear("Big", 4, 4))
        .build();
    let small = s.find_on_battlefield_named(P0, "Small").unwrap();
    let big = s.find_on_battlefield_named(P0, "Big").unwrap();
    let s = attack(&s, P0, &[small, big], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.player(P1).life, 18);
}

/// A 5/5 trampler P0 attacks with, blocked by P1's 0/3, assigning 3 to it
/// and 2 to P1, with `cover` (P1's) out: the position after the
/// assignment, the trampler and the blocker.
fn trample_into_a_cover(cover: CardDefinition) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, cover)
        .permanent(
            P0,
            bear("Trampler", 5, 5).with_keywords(&[Keyword::Trample]),
        )
        .permanent(P1, bear("Wall", 0, 3))
        .build();
    let trampler = s.find_on_battlefield_named(P0, "Trampler").unwrap();
    let wall = s.find_on_battlefield_named(P1, "Wall").unwrap();
    let s = resolve_top(&attack(&s, P0, &[trampler], P1));
    let s = resolve_top(&block(&s, P1, wall, trampler));
    assert!(
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. })),
        "{:?}",
        s.pending
    );
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![
                DamageAssignment {
                    target: Target::Object(wall),
                    amount: 3,
                },
                DamageAssignment {
                    target: Target::Player(P1),
                    amount: 2,
                },
            ],
        },
    );
    (s, trampler, wall)
}

/// Rules 615.10 / 615.7: one creature's combat damage to several things
/// the ability protects, more than X: its controller divides X among them
/// before the damage is dealt (Cover of Winter's ruling: a trampler
/// blocked, damage assigned to the blocker and to you).
#[test]
fn rule_615_7_n_of_a_sources_damage_is_divided_among_its_recipients() {
    let (s, trampler, wall) = trample_into_a_cover(test_cover(2));
    let Some(Decision::PreventionDivisionChoice {
        player,
        source,
        recipients,
        amount,
        ..
    }) = s.pending.clone()
    else {
        panic!("P1 divides the prevention: {:?}", s.pending);
    };
    assert_eq!((player, source, amount), (P1, trampler, 2));
    assert_eq!(recipients.len(), 2);
    assert!(recipients.contains(&(Target::Object(wall), 3)));
    assert!(recipients.contains(&(Target::Player(P1), 2)));
    assert_prompt_readable("prevention division", &s);
    let choose = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P1,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    // Not 2 in all, not a recipient, more than it's dealt.
    assert!(choose(vec![Target::Object(wall)]).is_err());
    assert!(choose(vec![Target::Player(P0), Target::Object(wall)]).is_err());
    assert!(choose(vec![Target::Player(P1); 3]).is_err());
    let me = choose(vec![Target::Player(P1), Target::Player(P1)]).unwrap();
    assert!(me.pending.is_none());
    assert_eq!(me.player(P1).life, 20);
    assert!(me.object(wall).is_none(), "the Wall was dealt 3");
    let wall_only = choose(vec![Target::Object(wall), Target::Object(wall)]).unwrap();
    assert_eq!(wall_only.player(P1).life, 18);
    assert_eq!(wall_only.object(wall).map(|o| o.damage), Some(1));
    let split = choose(vec![Target::Object(wall), Target::Player(P1)]).unwrap();
    assert_eq!(split.player(P1).life, 19);
    assert_eq!(split.object(wall).map(|o| o.damage), Some(2));
}

/// Rule 615.7: a division that can't change the outcome isn't asked: X
/// covers all of the creature's damage.
#[test]
fn rule_615_7_no_division_when_n_covers_the_sources_damage() {
    let (s, _, wall) = trample_into_a_cover(test_cover(5));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.object(wall).map(|o| o.damage), Some(0));
}

/// Rule 615.10: "combat damage" only: Lightning Bolt isn't prevented.
#[test]
fn rule_615_10_n_per_source_combat_only() {
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P0, test_cover(2)));
    let s = settle(&act(&s, GameAction::pass(P0)));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 17);
}

/// "If a source would deal damage to a player, you may prevent X of that
/// damage, where X is the number of Clerics you control" (Battletide
/// Alchemist).
fn test_alchemist() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-alchemist"),
        "Test Alchemist",
        "{0}",
        &["Kithkin", "Cleric"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        to_player: Some(Who::Any),
        from: Some(ObjectFilter::in_zone(FilterZone::Any)),
        amount: PreventionAmount::N(Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::creature().you_control().subtype("Cleric")),
            what: Aggregate::Count,
        })
        .optional(),
        then: None,
    }))
}

fn cleric() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-cleric"),
        "Test Cleric",
        "{0}",
        &["Human", "Cleric"],
        1,
        1,
    )
}

/// Rules 615.1 / 616.1: "you may prevent X of that damage": the ability's
/// controller chooses, as the damage would be dealt, whether it applies;
/// X counted then (two Clerics: 2 of Lightning Bolt's 3).
#[test]
fn rule_615_1_optional_static_prevention_is_asked_as_damage_would_be_dealt() {
    let (s, bolt) = bolt_at_p0(
        Scenario::new()
            .permanent(P0, test_alchemist())
            .permanent(P0, cleric()),
    );
    let s = act(&s, GameAction::pass(P0));
    let Some(Decision::OptionalPreventionChoice {
        player,
        source,
        recipient,
        damage,
        amount,
        ..
    }) = s.pending.clone()
    else {
        panic!("P0 chooses whether to prevent: {:?}", s.pending);
    };
    assert_eq!(
        (player, source, recipient, damage, amount),
        (P0, bolt, Target::Player(P0), 3, 2)
    );
    assert_prompt_readable("optional prevention", &s);
    assert_eq!(queries::choice_labels(&s).len(), 2, "prevent it, or don't");
    let yes = settle(&option(&s, P0, 1));
    assert!(yes.pending.is_none());
    assert_eq!(yes.player(P0).life, 19);
    let no = settle(&option(&s, P0, 0));
    assert_eq!(no.player(P0).life, 17);
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 2
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Rule 615.1: "a player": damage to an opponent is asked about too, of
/// the ability's controller; damage to a creature isn't.
#[test]
fn rule_615_1_optional_prevention_of_damage_to_any_player() {
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P1, test_alchemist()));
    let s = act(&s, GameAction::pass(P0));
    let Some(Decision::OptionalPreventionChoice { player, amount, .. }) = s.pending.clone() else {
        panic!("P1 chooses: {:?}", s.pending);
    };
    assert_eq!((player, amount), (P1, 1));
    assert_eq!(settle(&option(&s, P1, 1)).player(P0).life, 18);
    let s = Scenario::new()
        .permanent(P0, test_alchemist())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let alchemist = s.find_on_battlefield_named(P0, "Test Alchemist").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(alchemist)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.object(alchemist).map(|o| o.damage), Some(3));
}

/// Rules 615.1 / 616.1: a source dealing damage to both players at once:
/// the choice is made for each player separately (Battletide Alchemist's
/// ruling).
#[test]
fn rule_616_1_optional_prevention_is_chosen_for_each_player() {
    let quake = CardDefinition::sorcery(OracleId::new("test-quake"), "Test Quake", "{0}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachPlayer),
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .permanent(P0, test_alchemist())
        .card_in_hand(P0, quake)
        .build();
    let quake = s.find_in_hand_named(P0, "Test Quake").unwrap();
    let s = cast_from(&s, P0, quake, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    let Some(Decision::OptionalPreventionChoice {
        recipient: first, ..
    }) = s.pending.clone()
    else {
        panic!("asked about the first player: {:?}", s.pending);
    };
    let s = option(&s, P0, 1);
    let Some(Decision::OptionalPreventionChoice {
        recipient: second, ..
    }) = s.pending.clone()
    else {
        panic!("asked about the second player: {:?}", s.pending);
    };
    assert_ne!(first, second);
    let s = settle(&option(&s, P0, 0));
    assert!(s.pending.is_none());
    let life = |t: Target| match t {
        Target::Player(p) => s.player(p).life,
        _ => unreachable!(),
    };
    assert_eq!((life(first), life(second)), (19, 18));
}

/// Rules 615.1 / 616.1: combat damage is asked about too, before it's
/// dealt.
#[test]
fn rule_615_1_optional_prevention_of_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, test_alchemist())
        .permanent(P0, bear("Big", 4, 4))
        .build();
    let big = s.find_on_battlefield_named(P0, "Big").unwrap();
    let s = resolve_top(&attack(&s, P0, &[big], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::OptionalPreventionChoice { .. }))
            || s.turn.step == Step::CombatDamage
    });
    let Some(Decision::OptionalPreventionChoice { player, amount, .. }) = s.pending.clone() else {
        panic!("P1 chooses: {:?}", s.pending);
    };
    assert_eq!((player, amount), (P1, 1));
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P1).life, 17);
}

/// Rules 615.1 / 701.14a: the damage two fighting creatures deal is asked
/// about too, before it's dealt; the question shows the game as the spell's
/// instructions so far made it, and what's logged is told once.
#[test]
fn rule_615_1_optional_prevention_of_damage_dealt_by_fighting() {
    let guard = CardDefinition::enchantment(OracleId::new("test-guard"), "Test Guard", "{0}")
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::creature().you_control()),
            to_player: None,
            from: Some(ObjectFilter::in_zone(FilterZone::Any)),
            amount: PreventionAmount::All.optional(),
            then: None,
        }));
    let brawl = CardDefinition::sorcery(OracleId::new("test-brawl"), "Test Brawl", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::Sequence(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, guard)
        .permanent(P0, bear("Mine", 2, 3))
        .permanent(P1, bear("Theirs", 2, 3))
        .card_in_hand(P0, brawl)
        .build();
    let on = |s: &GameState, p, n: &str| s.find_on_battlefield_named(p, n).unwrap();
    let (mine, theirs) = (on(&s, P0, "Mine"), on(&s, P1, "Theirs"));
    let brawl = s.find_in_hand_named(P0, "Test Brawl").unwrap();
    let targets = vec![Target::Object(mine), Target::Object(theirs)];
    let s = cast_from(&s, P0, brawl, targets, Payment::from_pool()).unwrap();
    let before = act(&s, GameAction::pass(P0));
    let asked = act(&before, GameAction::pass(P1));
    let Some(Decision::OptionalPreventionChoice {
        player, recipient, ..
    }) = asked.pending.clone()
    else {
        panic!("P0 chooses whether to prevent: {:?}", asked.pending);
    };
    assert_eq!((player, recipient), (P0, Target::Object(mine)));
    assert_eq!(asked.player(P0).life, 22, "the life was gained first");
    let gained = |s: &GameState| {
        let text = queries::log_text(s);
        text.iter().filter(|l| l.contains("gains 2 life")).count()
    };
    assert_eq!(gained(&asked), 1);
    let json = serde_json::to_string(&asked).unwrap();
    let asked: GameState = serde_json::from_str(&json).unwrap();
    for (answer, damage) in [(1, 0), (0, 2)] {
        let s = option(&asked, P0, answer);
        assert!(s.pending.is_none());
        assert_eq!(s.player(P0).life, 22);
        assert_eq!(s.object(mine).unwrap().damage, damage);
        assert_eq!(s.object(theirs).unwrap().damage, 2);
        assert_eq!(gained(&s), 0, "told with the question");
    }
}

/// "If damage would be dealt to you, prevent that damage. Exile a card from
/// your graveyard for each 1 damage prevented this way." (Immortal Coil)
fn test_coil() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-coil"), "Test Coil", "{0}").with_ability(
        Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: None,
            amount: PreventionAmount::All,
            then: Some(Box::new(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard().you_own(),
                    count: Amount::EventAmount,
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ]))),
        }),
    )
}

/// Rules 615.5 / 608.2d: a prevention effect's additional effect that asks
/// a choice ("exile a card from your graveyard for each 1 damage prevented
/// this way") asks it of its player as the damage would be dealt, before
/// anything changes (`Decision::ReplacementEffectChoice`), then follows it
/// with the answer: three cards of four are exiled, no life is lost.
#[test]
fn rule_615_5_a_preventions_additional_effect_asks_its_choice() {
    let (s, _) = bolt_at_p0(
        Scenario::new()
            .permanent(P0, test_coil())
            .graveyard(P0, &[ISLAND, FOREST, GRIZZLY_BEARS, HILL_GIANT]),
    );
    let s = act(&s, GameAction::pass(P0));
    let candidates = match &s.pending {
        Some(Decision::ReplacementEffectChoice { player, choice, .. }) => {
            assert_eq!(*player, P0);
            match choice {
                EffectChoice::ChooseObjects { candidates, .. } => candidates.clone(),
                other => panic!("expected a choice of cards, got {other:?}"),
            }
        }
        other => panic!("expected the choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 4);
    let s = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: candidates[..3].to_vec(),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 20, "the damage was prevented");
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.exile.len(), 3);
}

/// Rules 615.1a / 105.1: "prevent all damage that would be dealt to a
/// creature by another creature if they share a color": the source is
/// judged against the creature that would be dealt the damage.
#[test]
fn a_static_prevention_relates_the_source_to_what_it_would_damage() {
    let plans = || {
        statics(
            "Plans",
            vec![StaticAbility::Prevent {
                combat: None,
                to: Some(ObjectFilter::creature()),
                to_player: None,
                from: Some(ObjectFilter::creature().not_affected().shares(
                    SharedQuality::Color,
                    ObjectFilter::in_zone(FilterZone::Any).affected(),
                )),
                amount: PreventionAmount::All,
                then: None,
            }],
        )
    };
    let pinger = |name: &str, colors: &[Color]| {
        five_five(name).with_color_indicator(colors).with_ability(
            Ability::activated(
                vec![],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("ping"),
        )
    };
    let s = Scenario::new()
        .permanent(P0, plans())
        .permanent(P0, pinger("Gold", &[Color::Red, Color::Green]))
        .permanent(P1, pinger("Red", &[Color::Red]))
        .permanent(P1, pinger("Blue", &[Color::Blue]))
        .permanent(P1, five_five("Grey"))
        .build();
    let of = |p, name| s.find_on_battlefield_named(p, name).unwrap();
    let gold = of(P0, "Gold");
    let ping = |target| {
        let i = ability_index(&s, gold, "ping");
        resolve_top(&activate(&s, P0, gold, i, vec![target], Payment::default()).unwrap())
    };
    for (victim, damage) in [
        (of(P1, "Red"), 0),
        (of(P1, "Blue"), 1),
        (of(P1, "Grey"), 1),
        // Not another creature.
        (gold, 1),
    ] {
        let s = ping(Target::Object(victim));
        assert_eq!(s.object(victim).unwrap().damage, damage, "{victim}");
    }
    assert_eq!(ping(Target::Player(P1)).player(P1).life, 19);
}

/// Rules 615.9 / 602.2b / 608.2h: "a source of your choice that shares a
/// color with the mana spent on this activation cost": the mana is read as
/// the ability resolves, and the source's colors again as it deals damage.
#[test]
fn a_chosen_source_shield_for_the_colors_of_mana_spent() {
    let sphere = || {
        let colored = ObjectFilter::in_zone(FilterZone::Any).any_of(
            Color::ALL
                .map(|c| {
                    ObjectFilter::in_zone(FilterZone::Any)
                        .color(c)
                        .amount_for_it_at_least(
                            Amount::ManaSpentToActivate(ManaSpent::OfType(ManaType::from_color(c))),
                            1,
                        )
                })
                .to_vec(),
        );
        CardDefinition::enchantment(OracleId::new("Sphere"), "Sphere", "{0}").with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
                vec![],
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .from_chosen_source(colored),
            )
            .with_text("prevent"),
        )
    };
    let board = |mana: [ManaType; 2]| {
        let mut sc = Scenario::new()
            .step(Step::BeginningOfCombat)
            .active_player(P1)
            .permanent(P0, sphere());
        for (name, color) in [
            ("Red", Color::Red),
            ("Green", Color::Green),
            ("Blue", Color::Blue),
        ] {
            sc = sc.permanent(P1, five_five(name).with_color_indicator(&[color]));
        }
        for m in mana {
            sc = sc.mana(P0, m, 1);
        }
        let s = act(&sc.build(), GameAction::pass(P1));
        let sphere = s.find_on_battlefield_named(P0, "Sphere").unwrap();
        let i = ability_index(&s, sphere, "prevent");
        resolve_top(&activate(&s, P0, sphere, i, vec![], Payment::from_pool()).unwrap())
    };
    let s = board([ManaType::Red, ManaType::Green]);
    let red = s.find_on_battlefield_named(P1, "Red").unwrap();
    let green = s.find_on_battlefield_named(P1, "Green").unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => {
            assert!(candidates.contains(&red) && candidates.contains(&green));
            assert_eq!(candidates.len(), 2);
        }
        other => panic!("expected the choice of a source, got {other:?}"),
    }
    let s = choose(&s, P0, vec![red]);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P1, &[red, green], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat || s.player(P0).life < 20
    });
    assert_eq!(s.player(P0).life, 15);
    // Colorless mana: no source shares a color with it.
    assert!(
        board([ManaType::Colorless, ManaType::Colorless])
            .pending
            .is_none()
    );
}

/// P0's 5/5 with `ability` ("{0}: shield") attacks, two of P1's 2/2s block
/// it, and P0 activates the ability before damage; then combat ends.
fn doubly_blocked(targets: Vec<TargetSpec>, shield: Effect, chosen: Vec<Target>) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, shielder("Treefolk", targets, "shield", shield))
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let treefolk = s.find_on_battlefield_named(P0, "Treefolk").unwrap();
    let s = attack(&s, P0, &[treefolk], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = [BEAR_CUB, GRIZZLY_BEARS]
        .iter()
        .map(|c| BlockDeclaration {
            blocker: s.find_on_battlefield(P1, c).unwrap(),
            attacker: treefolk,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    let s = use_ability(&s, P0, treefolk, "shield", chosen);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(treefolk).unwrap().damage, 0);
    s
}

/// Rules 615.8 / 510.2: "the next time damage would be dealt to this
/// creature" is all the damage dealt to it at that time, whatever its
/// sources (Mirrorwood Treefolk's ruling), and what else the effect does
/// happens once, for all of it.
#[test]
fn the_next_time_covers_damage_from_several_sources_at_once() {
    let this = || DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).next_time();
    let s = doubly_blocked(
        vec![TargetSpec::any_target()],
        this().redirect_to(DamageTo::Target(0)).effect(),
        vec![Target::Player(P1)],
    );
    assert_eq!(s.player(P1).life, 16);

    let gain = Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::EventAmount,
    };
    let s = doubly_blocked(vec![], this().then(gain).effect(), vec![]);
    assert_eq!(s.player(P0).life, 24);
    let gains = s
        .history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::LifeGained { .. }))
        .count();
    assert_eq!(gains, 1);
}

/// Rule 614.5: an effect that has modified damage doesn't modify it again
/// once it's redirected: doubled, then dealt to another creature, it's
/// doubled once.
#[test]
fn redirected_damage_isnt_modified_by_the_same_effect_twice() {
    let double = CardDefinition::enchantment(OracleId::new("test-furnace"), "Furnace", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(ObjectFilter::in_zone(FilterZone::Any), None, None),
            instead: Instead::Double,
        }));
    let shield = DamageShield::to(DamageTo::Players(PlayerRef::Controller))
        .redirect_to(DamageTo::Target(0))
        .effect();
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(P0, double)
            .permanent(
                P0,
                shielder("Shield", vec![TargetSpec::creature()], "shield", shield),
            )
            .permanent(
                P0,
                CardDefinition::creature(OracleId::new("big"), "Big", "{0}", &["Beast"], 1, 20),
            ),
    );
    let shield = s.find_on_battlefield_named(P0, "Shield").unwrap();
    let big = s.find_on_battlefield_named(P0, "Big").unwrap();
    let (s, _) = p1_bolts(&s, Target::Player(P0));
    let s = use_ability(&s, P0, shield, "shield", vec![Target::Object(big)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(big).unwrap().damage, 6);
}

/// Rule 614.5: two "all damage" redirection shields pointing at each other
/// each apply once.
#[test]
fn redirection_shields_at_each_other_apply_once_each() {
    let give = |name: &str| {
        shielder(
            name,
            vec![TargetSpec::creature()],
            "shield",
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .redirect_to(DamageTo::Target(0))
                .effect(),
        )
    };
    let s = p1_can_bolt(
        Scenario::new()
            .permanent(P0, give("A"))
            .permanent(P0, give("B")),
    );
    let a = s.find_on_battlefield_named(P0, "A").unwrap();
    let b = s.find_on_battlefield_named(P0, "B").unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(a));
    let s = use_ability(&s, P0, a, "shield", vec![Target::Object(b)]);
    let s = act(&s, GameAction::pass(P1));
    let s = use_ability(&s, P0, b, "shield", vec![Target::Object(a)]);
    let s = settle(&s);
    assert_eq!(s.object(a).unwrap().damage, 3);
    assert_eq!(s.object(b).unwrap().damage, 0);
}

/// Rules 614.1a / 615.1a: "if a source would deal N or more damage, it
/// deals M instead" lowers only what's more than M; "N or less damage,
/// prevent that damage" leaves a greater event whole.
#[test]
fn damage_lowered_to_a_maximum_and_small_damage_prevented() {
    let with = |ability: StaticAbility| {
        let s = p1_can_bolt(Scenario::new().permanent(
            P0,
            five_five("Giant").with_ability(Ability::Static(ability)),
        ));
        let giant = s.find_on_battlefield_named(P0, "Giant").unwrap();
        let (s, _) = p1_bolts(&s, Target::Object(giant));
        settle(&s).object(giant).unwrap().damage
    };
    let lower = |n: i32| StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(ObjectFilter::in_zone(FilterZone::Any), None, None),
        instead: Instead::LowerTo(Amount::Fixed(n)),
    };
    assert_eq!(with(lower(2)), 2);
    assert_eq!(with(lower(3)), 3);
    assert_eq!(with(lower(4)), 3);
    // "Deals N damage instead", whatever it would deal.
    let set = |n: i32| StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(ObjectFilter::in_zone(FilterZone::Any), None, None),
        instead: Instead::SetTo(Amount::Fixed(n)),
    };
    assert_eq!(with(set(2)), 2);
    assert_eq!(with(set(4)), 4);
    let small = |n: i32| StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::AllIfAtMost(Amount::Fixed(n)),
        then: None,
    };
    assert_eq!(with(small(2)), 3);
    assert_eq!(with(small(3)), 0);
}

/// Rule 614.9: "deals that damage to its controller instead".
#[test]
fn damage_redirected_to_the_sources_controller() {
    let judgment = || {
        CardDefinition::enchantment(OracleId::new("test-judgment"), "Judgment", "{0}").with_ability(
            Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::damage_to_player(Who::You, Some(ObjectFilter::spell()), None),
                instead: Instead::RedirectToSourcesController,
            }),
        )
    };
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P0, judgment()));
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    // Your own spell's damage to you is dealt to you.
    let (s, _) = bolt_at_p0(Scenario::new().permanent(P1, judgment()));
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
}

/// Rules 105.2c / 609.7 / 702.16e: "black and red permanents and spells are
/// colorless sources of damage": a red spell's damage gets past protection
/// from red and past "prevent all damage from red sources", and a red
/// creature isn't a red source to choose, but the spell is still red to
/// target with (702.16b) and to trigger on.
#[test]
fn rule_609_7_a_colorless_source_of_damage() {
    let red = || ObjectFilter::in_zone(FilterZone::Any).color(Color::Red);
    let flame = |on: bool| {
        let card = CardDefinition::enchantment(OracleId::new("test-flame"), "Flame", "{0}");
        if on {
            card.with_ability(Ability::Static(StaticAbility::ColorlessDamageSources {
                what: red(),
            }))
        } else {
            card
        }
    };
    let ward = CardDefinition::creature(OracleId::new("test-ward"), "Ward", "{0}", &[], 3, 3)
        .with_ability(Ability::ProtectionFrom(red()));
    let shelter = CardDefinition::enchantment(OracleId::new("test-shelter"), "Shelter", "{0}")
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: Some(red()),
            amount: PreventionAmount::All,
            then: None,
        }));
    let sweep = CardDefinition::instant(OracleId::new("test-sweep"), "Sweep", "{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::damage(1, DamageTo::Each(ObjectFilter::creature())),
            Effect::damage(1, DamageTo::Players(PlayerRef::EachOpponent)),
        ]),
    );
    let bolt = CardDefinition::instant(OracleId::new("test-dart"), "Dart", "{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0));
    for on in [false, true] {
        let s = Scenario::new()
            .permanent(P1, flame(on))
            .permanent(P1, ward.clone())
            .permanent(P1, shelter.clone())
            .card_in_hand(P0, sweep.clone())
            .card_in_hand(P0, bolt.clone())
            .mana(P0, ManaType::Red, 2)
            .build();
        let ward = s.find_on_battlefield_named(P1, "Ward").unwrap();
        let dart = s.find_in_hand_named(P0, "Dart").unwrap();
        assert!(
            cast_from(
                &s,
                P0,
                dart,
                vec![Target::Object(ward)],
                Payment::from_pool()
            )
            .is_err(),
            "the spell is red to protection's targeting"
        );
        let sweep = s.find_in_hand_named(P0, "Sweep").unwrap();
        let s = resolve_top(&cast_from(&s, P0, sweep, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.object(ward).unwrap().damage, i32::from(on));
        assert_eq!(s.player(P1).life, 20 - i32::from(on));
    }
}

/// Rules 615.1a / 107.1a: "the next time a source of your choice would deal
/// damage to you this turn, prevent half that damage, rounded down"; a
/// second shield prevents half of what's left (616.1f).
#[test]
fn a_shield_can_prevent_half_the_damage() {
    let sphere = || {
        CardDefinition::instant(OracleId::new("test-sphere"), "Sphere", "{0}").spell(
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next_time()
                .half()
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
    };
    let five = CardDefinition::instant(OracleId::new("test-five"), "Five", "{0}")
        .spell(vec![TargetSpec::player()], Effect::damage(5, 0));
    let mut s = Scenario::new()
        .card_in_hand(P0, five)
        .card_in_hand(P0, sphere())
        .card_in_hand(P0, sphere())
        .build();
    let card = s.find_in_hand_named(P0, "Five").unwrap();
    s = cast_from(&s, P0, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let source = spell_at(&s, 0);
    for _ in 0..2 {
        let card = s.find_in_hand_named(P0, "Sphere").unwrap();
        s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        s = choose(&s, P0, vec![source]);
    }
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18, "5, then 3, then 2");
}

/// Rules 614.9 / 614.1a: "until end of turn, if damage would be dealt to any
/// creature, you may have that damage dealt to you instead": asked for each
/// damage as it would be dealt.
#[test]
fn a_player_may_have_damage_to_a_creature_dealt_to_them_instead() {
    let martyr = CardDefinition::instant(OracleId::new("test-martyr"), "Martyr", "{0}").spell(
        vec![],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(
                ObjectFilter::in_zone(FilterZone::Any),
                Some(ObjectFilter::creature()),
                None,
            ),
            instead: Instead::Optional(Box::new(Instead::RedirectToYou)),
        })]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, martyr)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Martyr").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_prompt_readable("redirect the damage", &s);
    assert!(matches!(
        s.pending,
        Some(Decision::OptionalRedirection {
            player: P0,
            amount: 3,
            ..
        })
    ));
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).life, 17);
    assert!(yes.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).life, 20);
    assert!(no.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// "If a spell or ability that targets that creature would cause a source to
/// deal damage to it this turn, prevent that damage" (rules 615.1, 115.1):
/// damage from what doesn't target it is dealt.
#[test]
fn damage_can_be_prevented_only_from_what_targets_the_creature() {
    let silhouette = CardDefinition::instant(OracleId::new("test-silhouette"), "Silhouette", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::rule_about(Objects::Target(0), |it| StaticAbility::Conditional {
                condition: Condition::ResolvingTargets(it.clone()),
                ability: Box::new(StaticAbility::Prevent {
                    combat: None,
                    to: Some(it),
                    to_player: None,
                    from: None,
                    amount: PreventionAmount::All,
                    then: None,
                }),
            }),
        );
    let sweep = CardDefinition::instant(OracleId::new("test-sweep"), "Sweep", "{0}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, silhouette)
        .card_in_hand(P0, sweep)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let on_bear = || vec![Target::Object(bear)];
    let card = s.find_in_hand_named(P0, "Silhouette").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, on_bear(), Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        on_bear(),
        Payment::from_pool(),
    ));
    assert!(s.object(bear).is_some(), "the bolt targets it");
    let card = s.find_in_hand_named(P0, "Sweep").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(bear).is_none());
}
