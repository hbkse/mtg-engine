//! Equipment and Auras: equip targets and timing, moving Equipment,
//! fizzling, attach-on-enter, control changes, protection and hexproof.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

/// The index of the source's equip ability.
fn equip_index(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .expect("no equip ability")
}

fn equip(
    s: &GameState,
    equipment: ObjectId,
    creature: ObjectId,
    lands: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let index = equip_index(s, equipment);
    activate(
        s,
        P0,
        equipment,
        index,
        vec![Target::Object(creature)],
        Payment::tap(lands),
    )
}

#[test]
fn equip_only_targets_a_creature_you_control() {
    // Rule 702.6a.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FIRESHRIEKER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let shrieker = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(equip(&s, shrieker, theirs, &mountains).is_err());
}

#[test]
fn equipment_moves_to_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &FIRESHRIEKER, P0, &BEAR_CUB)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let shrieker = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    let s = resolve_top(&equip(&s, shrieker, lions, &mountains).unwrap());
    assert_eq!(s.object(shrieker).unwrap().attached_to, Some(lions));
    assert!(s.has_keyword(lions, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn equip_fizzles_if_the_creature_leaves_in_response() {
    // Rule 608.2b: the only target is gone, so the ability does nothing and
    // the Equipment stays where it was.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &FIRESHRIEKER, P0, &SAVANNAH_LIONS)
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[HEROS_DOWNFALL])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let shrieker = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = equip(&s, shrieker, bear, &mountains).unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::tap(&swamps),
    ));
    assert!(s.object(bear).is_none());
    assert_eq!(s.stack.len(), 1, "equip still on the stack");
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.object(shrieker).unwrap().attached_to, Some(lions));
}

#[test]
fn celestial_armor_attaches_as_it_enters() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .hand(P0, &[CELESTIAL_ARMOR])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Flash: castable in the upkeep.
    let s = resolve_top(&cast(
        &s,
        P0,
        &CELESTIAL_ARMOR,
        vec![],
        Payment::tap(&plains),
    ));
    // The enters trigger targets a creature you control.
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Object(bear)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let armor = s.find_on_battlefield(P0, &CELESTIAL_ARMOR).unwrap();
    assert_eq!(s.object(armor).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn equipment_stays_attached_when_its_control_changes() {
    // Rule 301.5d: the Equipment's controller is separate from the
    // equipped creature's; gaining control of it doesn't move it.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FIRESHRIEKER, P0, &BEAR_CUB)
        .battlefield(P1, &[ISLAND; 6])
        .hand(P1, &[CONFISCATE])
        .active_player(P1)
        .build();
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let shrieker = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CONFISCATE,
        vec![Target::Object(shrieker)],
        Payment::tap(&islands),
    ));
    assert_eq!(s.object(shrieker).unwrap().controller, P1);
    assert_eq!(s.object(shrieker).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn swiftfoot_boots_hexproof_stops_opponents_but_not_you() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[HEROS_DOWNFALL])
        .battlefield(P1, &[BEAR_CUB, SWAMP, SWAMP, SWAMP])
        .attached(P1, &SWIFTFOOT_BOOTS, P1, &BEAR_CUB)
        .hand(P1, &[UNTAMED_HUNGER])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Hexproof) && s.has_keyword(bear, Keyword::Haste));
    assert!(
        try_cast(
            &s,
            P0,
            &HEROS_DOWNFALL,
            vec![Target::Object(bear)],
            Payment::tap(&swamps)
        )
        .is_err()
    );
    // Its controller can still enchant it (on their turn).
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB, SWAMP, SWAMP, SWAMP])
        .attached(P1, &SWIFTFOOT_BOOTS, P1, &BEAR_CUB)
        .hand(P1, &[UNTAMED_HUNGER])
        .build();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &UNTAMED_HUNGER,
        vec![Target::Object(bear)],
        Payment::tap(&swamps),
    ));
    assert_eq!(s.power(bear), Some(4));
}

#[test]
fn aura_spell_fizzles_when_its_target_leaves() {
    // Rule 608.2b / 608.3b: the Aura goes to the graveyard instead of
    // entering unattached.
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, BEAR_CUB])
        .hand(P0, &[UNTAMED_HUNGER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[HEROS_DOWNFALL])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let their_swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &UNTAMED_HUNGER,
        vec![Target::Object(bear)],
        Payment::tap(&swamps),
    );
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::tap(&their_swamps),
    ));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &UNTAMED_HUNGER).is_none());
    assert!(s.find_in_graveyard(P0, &UNTAMED_HUNGER).is_some());
}

#[test]
fn aura_targets_follow_enchant_and_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, FOREST, FOREST, FOREST, BEAR_CUB])
        .hand(P0, &[PACIFISM, NEW_HORIZONS])
        .battlefield(P1, &[PROGENITUS])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let progenitus = s.find_on_battlefield(P1, &PROGENITUS).unwrap();
    // Protection from everything: no Auras (702.16b).
    assert!(
        try_cast(
            &s,
            P0,
            &PACIFISM,
            vec![Target::Object(progenitus)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    // "Enchant land" can't target a creature (303.4a).
    assert!(
        try_cast(
            &s,
            P0,
            &NEW_HORIZONS,
            vec![Target::Object(bear)],
            Payment::tap(&forests)
        )
        .is_err()
    );
}

#[test]
fn pacifism_stops_attacks_and_confiscate_steals() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "enchanted creature can't attack"
    );

    // Confiscate: P0 now controls the creature, and it's summoning sick
    // for them (302.6).
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[CONFISCATE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFISCATE,
        vec![Target::Object(bear)],
        Payment::tap(&islands),
    ));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let confiscate = s.find_on_battlefield(P0, &CONFISCATE).unwrap();
    assert_eq!(s.object(confiscate).unwrap().attached_to, Some(bear));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "summoning sick under its new controller"
    );
}

#[test]
fn imprisoned_in_the_moon_turns_a_planeswalker_into_a_land() {
    // Layer 4 and 6: a colorless land with only "{T}: Add {C}". It's no
    // longer a planeswalker, so it doesn't die from 0 loyalty or attacks.
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[IMPRISONED_IN_THE_MOON])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE, BEAR_CUB])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPRISONED_IN_THE_MOON,
        vec![Target::Object(ajani)],
        Payment::tap(&islands),
    ));
    let ch = s.characteristics(ajani).unwrap();
    assert_eq!(ch.types, vec![CardType::Land]);
    assert!(ch.colors.is_empty());
    let abilities = s.abilities_of(ajani);
    assert_eq!(abilities.len(), 1, "only the mana ability: {abilities:?}");
}

/// Rule 702.5d: an Aura with "enchant player" targets a player (never a
/// permanent) and enters attached to that player; "enchanted player"
/// refers to them.
#[test]
fn curse_of_deaths_hold_enchants_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[CURSE_OF_DEATHS_HOLD])
        .mana(P0, ManaType::Black, 5)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ours = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CURSE_OF_DEATHS_HOLD,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "can't target a permanent"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_DEATHS_HOLD,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let curse = s.find_on_battlefield(P0, &CURSE_OF_DEATHS_HOLD).unwrap();
    assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
    assert_eq!(s.power(theirs), Some(1));
    assert_eq!(s.power(ours), Some(2));
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
        "a 2/1 became 1/0"
    );
}

/// Rules 702.16i / 702.16n: Spectra Ward gives protection from each color
/// ("doesn't remove Auras"): a colored spell can't target the creature, but
/// the white Aura already on it stays attached.
#[test]
fn spectra_ward_protection_that_doesnt_remove_auras() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &ANGELIC_DESTINY, P1, &BEAR_CUB)
        .attached(P1, &SPECTRA_WARD, P1, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    // State-based actions run as P1 gets priority: the Auras stay.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.find_on_battlefield(P1, &ANGELIC_DESTINY).is_some());
    assert!(s.find_on_battlefield(P1, &SPECTRA_WARD).is_some());
    assert_eq!(s.power(bear), Some(2 + 4 + 2));
}

/// Rule 303.4f: "return this card from your graveyard to the battlefield
/// attached to target creature you control": the effect says what the Aura
/// enchants (there's no choice as it enters); 303.4i: if it can't legally
/// enchant that, it stays where it is.
#[test]
fn aura_put_onto_the_battlefield_attached_to_a_target() {
    let rescue = |target: TargetSpec| {
        CardDefinition::aura(
            OracleId::new("test-rescue"),
            "Test Rescue",
            "{0}",
            ObjectFilter::creature(),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![target],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: Some(Objects::Target(0)),
                },
            )
        }))
    };
    // Its abilities: enchant (0), the anthem (1), the return (2).
    let s = Scenario::new()
        .card_in_graveyard(P0, rescue(TargetSpec::creature().you_control()))
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let card = s.find_in_graveyard_named(P0, "Test Rescue").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            2,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.pending.is_none(), "no choice of what it enchants");
    let aura = s.find_on_battlefield_named(P0, "Test Rescue").unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(4));

    // A land it can't enchant: the Aura stays in the graveyard.
    let s = Scenario::new()
        .card_in_graveyard(P0, rescue(TargetSpec::permanent().you_control()))
        .battlefield(P0, &[FOREST])
        .build();
    let card = s.find_in_graveyard_named(P0, "Test Rescue").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            2,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard_named(P0, "Test Rescue").is_some());
    assert!(s.find_on_battlefield_named(P0, "Test Rescue").is_none());
}

/// Rules 301.5c, 701.3a-b, 704.5n: "This Equipment can be attached only to
/// a creature with toughness 4 or greater": equipping a smaller creature
/// does nothing (the Equipment doesn't move), and once the equipped
/// creature's toughness drops below 4 it becomes unattached.
#[test]
fn rule_701_3b_equipment_attached_only_to_matching_creatures() {
    let smasher = CardDefinition::artifact(OracleId::new("test-smasher"), "Test Smasher", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::AttachOnlyTo(
            ObjectFilter::creature().min_toughness(4),
        )))
        .with_ability(Ability::equip("{1}"));
    let s = Scenario::new()
        .permanent(P0, smasher)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, FOREST, FOREST])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let smasher = s.find_on_battlefield_named(P0, "Test Smasher").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&equip(&s, smasher, bears, &forests[..1]).unwrap());
    assert_eq!(s.object(smasher).unwrap().attached_to, None, "toughness 2");
    // Giant Growth: the Bears are 5/5 until end of turn.
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::tap(&forests[1..2]),
    ));
    let s = resolve_top(&equip(&s, smasher, bears, &forests[2..3]).unwrap());
    assert_eq!(s.object(smasher).unwrap().attached_to, Some(bears));
    // At cleanup the Bears are 2/2 again: unattached (704.5n).
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.object(smasher).unwrap().attached_to, None);
    assert!(s.object(smasher).unwrap().is_on_battlefield());
}

/// Rules 301.5e / 702.16c-d / 303.4i: an Equipment put onto the battlefield
/// attached to a creature it can't equip (protection from it, "can't be
/// equipped", an Equipment that can be attached only to others) enters
/// unattached, so it never is attached to it; an Aura stays where it is.
#[test]
fn rule_301_5e_an_equipment_that_cant_equip_enters_unattached() {
    let forge = CardDefinition::sorcery(OracleId::new("test-forge"), "Test Forge", "{0}").spell(
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard()),
            TargetSpec::creature(),
        ],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: Some(Objects::Target(1)),
            tapped: false,
            counters: vec![],
        },
    );
    let creature =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{1}", &["Human"], 1, 1);
    let from_artifacts = Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    );
    let from_enchantments = Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
    );
    let bare = Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeEquipped,
    });
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::BecameAttached)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a permanent becomes attached to another, you gain 1 life."),
        );
    let sword = CardDefinition::equipment(OracleId::new("test-sword"), "Test Sword", "{1}", "{1}");
    let choosy =
        CardDefinition::equipment(OracleId::new("test-choosy"), "Test Choosy", "{1}", "{1}")
            .with_ability(Ability::Static(StaticAbility::AttachOnlyTo(
                ObjectFilter::creature().min_toughness(4),
            )));
    let aura = CardDefinition::aura(
        OracleId::new("test-aura"),
        "Test Aura",
        "{1}",
        ObjectFilter::creature(),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, creature("Anyone"))
        .permanent(P0, creature("Purist").with_ability(from_artifacts))
        .permanent(P0, creature("Skeptic").with_ability(from_enchantments))
        .permanent(P0, creature("Bare").with_ability(bare))
        .card_in_graveyard(P0, sword)
        .card_in_graveyard(P0, choosy)
        .card_in_graveyard(P0, aura)
        .card_in_hand(P0, forge)
        .build();
    let forged = |what: &str, to: &str| {
        let card = s.find_in_hand_named(P0, "Test Forge").unwrap();
        let what_card = s.find_in_graveyard_named(P0, what).unwrap();
        let host = s.find_on_battlefield_named(P0, to).unwrap();
        let targets = vec![Target::Object(what_card), Target::Object(host)];
        let s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
        let on = s
            .find_on_battlefield_named(P0, what)
            .map(|id| s.object(id).unwrap().attached_to == Some(host));
        assert_eq!(
            s.stack.len(),
            usize::from(on == Some(true)),
            "{what} to {to}"
        );
        on
    };
    assert_eq!(forged("Test Sword", "Anyone"), Some(true));
    assert_eq!(forged("Test Sword", "Skeptic"), Some(true));
    assert_eq!(forged("Test Sword", "Purist"), Some(false));
    assert_eq!(forged("Test Sword", "Bare"), Some(false));
    assert_eq!(forged("Test Choosy", "Anyone"), Some(false));
    assert_eq!(forged("Test Aura", "Purist"), Some(true));
    assert_eq!(
        forged("Test Aura", "Skeptic"),
        None,
        "it stays in the graveyard"
    );
}

/// Rules 301.5b / 702.16d: an effect that would attach an Equipment to a
/// creature with protection from it leaves it where it is.
#[test]
fn rule_301_5b_an_equipment_doesnt_move_to_a_protected_creature() {
    let mover = CardDefinition::sorcery(OracleId::new("test-mover"), "Test Mover", "{0}").spell(
        vec![TargetSpec::permanent(), TargetSpec::creature()],
        Effect::Attach {
            what: Objects::Target(0),
            to: Objects::Target(1),
        },
    );
    let purist = CardDefinition::creature(
        OracleId::new("test-purist"),
        "Test Purist",
        "{1}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    ));
    let sword = CardDefinition::equipment(OracleId::new("test-sword"), "Test Sword", "{1}", "{0}");
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, sword)
        .permanent(P0, purist)
        .card_in_hand(P0, mover)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sword = s.find_on_battlefield_named(P0, "Test Sword").unwrap();
    let purist = s.find_on_battlefield_named(P0, "Test Purist").unwrap();
    let s = resolve_top(&equip(&s, sword, bears, &[]).unwrap());
    assert_eq!(s.object(sword).unwrap().attached_to, Some(bears));
    let card = s.find_in_hand_named(P0, "Test Mover").unwrap();
    let targets = vec![Target::Object(sword), Target::Object(purist)];
    let s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
    assert_eq!(
        s.object(sword).unwrap().attached_to,
        Some(bears),
        "it doesn't move"
    );
}

/// Two Curses P0 controls, one on each player, and a free sorcery that does
/// `effect`.
fn two_curses(filter: ControllerFilter, effect: Effect) -> (GameState, ObjectId, ObjectId) {
    let curse = |name: &str| {
        CardDefinition::aura_enchanting_player(OracleId::new("test-curse"), name, "{1}", filter)
            .with_subtypes(&["Aura", "Curse"])
    };
    let mover = CardDefinition::sorcery(OracleId::new("test-mover"), "Test Mover", "{0}")
        .spell(vec![], effect);
    let mut s = Scenario::new()
        .permanent(P0, curse("On You"))
        .permanent(P0, curse("On Them"))
        .card_in_hand(P0, mover)
        .build();
    let yours = s.find_on_battlefield_named(P0, "On You").unwrap();
    let theirs = s.find_on_battlefield_named(P0, "On Them").unwrap();
    s.object_mut(yours).unwrap().attached_to_player = Some(P0);
    s.object_mut(theirs).unwrap().attached_to_player = Some(P1);
    (s, yours, theirs)
}

fn cast_mover(s: &GameState) -> GameState {
    let mover = s.find_in_hand_named(P0, "Test Mover").unwrap();
    resolve_top(&cast_from(s, P0, mover, vec![], Payment::from_pool()).unwrap())
}

/// Every Curse.
fn curses() -> Objects {
    Objects::Matching(ObjectFilter::permanent().subtype("Curse"))
}

/// Rules 701.3a-b / 303.4j: "attach [these] to one of your opponents. If you
/// do": only one that moved counts, and it gets a new timestamp (613.7e).
#[test]
fn rule_701_3b_attaching_an_aura_to_an_opponent_counts_those_that_moved() {
    let effect = |attach: Effect| {
        Effect::seq(vec![
            attach.named("moved"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("moved"),
            },
        ])
    };
    for attach in [
        Effect::attach_to_an_opponent(curses()),
        Effect::attach_to_another_random_opponent(curses()),
    ] {
        let (s, yours, theirs) = two_curses(ControllerFilter::Any, effect(attach));
        let before = s.object(yours).unwrap().timestamp;
        let s = cast_mover(&s);
        assert_eq!(s.object(yours).unwrap().attached_to_player, Some(P1));
        assert_eq!(s.object(theirs).unwrap().attached_to_player, Some(P1));
        assert!(s.object(yours).unwrap().timestamp > before);
        assert_eq!(s.player(P0).life, 21, "one of them moved");
    }
}

/// Rule 303.4j: an Aura that can't enchant that player doesn't move, and
/// "if you do" is no.
#[test]
fn rule_303_4j_an_aura_that_cant_enchant_an_opponent_stays() {
    let (s, yours, _) = two_curses(
        ControllerFilter::You,
        Effect::seq(vec![
            Effect::attach_to_an_opponent(curses()).named("moved"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("moved"),
            },
        ]),
    );
    let s = cast_mover(&s);
    assert_eq!(s.object(yours).unwrap().attached_to_player, Some(P0));
    assert_eq!(s.player(P0).life, 20);
}

/// "Attach it to a player": its controller chooses, among every player it
/// can enchant.
#[test]
fn rule_303_4j_attaching_an_aura_to_a_player_of_your_choice() {
    let on_you = Objects::Matching(
        ObjectFilter::permanent().with(Predicate::AttachedToPlayer(ControllerFilter::You)),
    );
    let (s, yours, _) = two_curses(ControllerFilter::Any, Effect::attach_to_a_player(on_you));
    let s = cast_mover(&s);
    assert!(matches!(
        &s.pending,
        Some(Decision::ChoosePlayer { player: P0, candidates, .. }) if candidates.len() == 2
    ));
    let stays = option(&s, P0, 0);
    assert_eq!(stays.object(yours).unwrap().attached_to_player, Some(P0));
    let moves = option(&s, P0, 1);
    assert_eq!(moves.object(yours).unwrap().attached_to_player, Some(P1));
}

/// Rules 701.3a-b, 702.16c-d: an effect doesn't attach an Aura, Equipment
/// or Fortification to a permanent with protection from it (it stays where
/// it is), nor (702.16n) one whose protection wouldn't have removed it.
#[test]
fn an_effect_doesnt_attach_to_a_permanent_with_protection() {
    let red = || ObjectFilter::in_zone(FilterZone::Any).color(Color::Red);
    let bear = |id: &str, name: &str| {
        CardDefinition::creature(OracleId::new(id), name, "{0}", &["Bear"], 2, 2)
    };
    let land = |id: &str, name: &str| {
        CardDefinition::land(OracleId::new(id), name).with_subtypes(&["Forest"])
    };
    let aura = CardDefinition::aura(
        OracleId::new("test-aura"),
        "Red Aura",
        "{R}",
        ObjectFilter::creature(),
    );
    let sword = CardDefinition::artifact(OracleId::new("test-sword"), "Red Sword", "{R}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"));
    let fort = CardDefinition::artifact(OracleId::new("test-red-fort"), "Red Fort", "{R}")
        .with_subtypes(&["Fortification"])
        .with_ability(Ability::fortify("{1}"));
    let keeping = Ability::ProtectionKeepingAuras {
        from: red(),
        keeps: ObjectFilter::permanent().subtype("Aura"),
    };
    let s = Scenario::new()
        .permanent(P0, bear("test-plain", "Plain"))
        .permanent(P0, bear("test-other", "Other"))
        .permanent(
            P0,
            bear("test-warded", "Warded").with_ability(Ability::ProtectionFrom(red())),
        )
        .permanent(P0, bear("test-keeper", "Keeper").with_ability(keeping))
        .permanent(P0, land("test-land", "Ground"))
        .permanent(P0, land("test-land-2", "Field"))
        .permanent(
            P0,
            land("test-land-3", "Bastion").with_ability(Ability::ProtectionFrom(red())),
        )
        .permanent(P0, aura)
        .permanent(P0, sword)
        .permanent(P0, fort)
        .build();
    let on = |s: &GameState, name: &str| s.find_on_battlefield_named(P0, name).unwrap();
    let mut s = s;
    for (what, to) in [
        ("Red Aura", "Plain"),
        ("Red Sword", "Plain"),
        ("Red Fort", "Ground"),
    ] {
        let to = on(&s, to);
        let what = on(&s, what);
        s.object_mut(what).unwrap().attached_to = Some(to);
    }
    let attach = |what: &str, to: &str| {
        let named = |name: &str| Objects::Matching(ObjectFilter::permanent().named(name));
        let card = CardDefinition::instant(OracleId::new("test-attach"), "Attach", "{0}").spell(
            vec![],
            Effect::Attach {
                what: named(what),
                to: named(to),
            },
        );
        let s = Scenario::new().card_in_hand(P0, card).add_to(&s);
        let card = s.find_in_hand_named(P0, "Attach").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let host = s.object(on(&s, what)).unwrap().attached_to.unwrap();
        s.object(host).unwrap().card.name.to_string()
    };
    for what in ["Red Aura", "Red Sword"] {
        assert_eq!(attach(what, "Other"), "Other", "{what}");
        assert_eq!(attach(what, "Warded"), "Plain", "{what}");
        assert_eq!(attach(what, "Keeper"), "Plain", "{what}");
    }
    assert_eq!(attach("Red Fort", "Field"), "Field");
    assert_eq!(attach("Red Fort", "Bastion"), "Ground");
}

/// Rules 702.16d / 704.5n: a Fortification on a permanent that has
/// protection from it becomes unattached.
#[test]
fn a_fortification_falls_off_a_land_with_protection_from_it() {
    let fort = CardDefinition::artifact(OracleId::new("test-red-fort"), "Red Fort", "{R}")
        .with_subtypes(&["Fortification"])
        .with_ability(Ability::fortify("{1}"));
    let land = CardDefinition::land(OracleId::new("test-land-3"), "Bastion").with_ability(
        Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red)),
    );
    let mut s = Scenario::new()
        .permanent(P0, land)
        .permanent(P0, fort)
        .build();
    let on = |s: &GameState, name: &str| s.find_on_battlefield_named(P0, name).unwrap();
    let (fort, land) = (on(&s, "Red Fort"), on(&s, "Bastion"));
    s.object_mut(fort).unwrap().attached_to = Some(land);
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.object(fort).unwrap().attached_to, None);
}
