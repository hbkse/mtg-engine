//! The layer system (rule 613): sublayer 7d, timestamps, dependency, and
//! effects that keep applying across layers; a static's amount counted for
//! each object it affects (611.3a, 613.4c); creature types (205.3m).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Rules 613.4b / 608.2h: "until end of turn, this creature's base power
/// becomes equal to the number of Forests you control" sets only the base
/// power, to the number counted as it resolves; the toughness and the
/// later layers (a +1/+1 counter, 7c) still apply, and it ends at cleanup.
#[test]
fn setting_only_the_base_power_leaves_the_toughness() {
    const SAUCER: OracleId = OracleId::from_static("test-saucer");
    let saucer = CardDefinition::creature(SAUCER, "Test Saucer", "{2}", &["Construct"], 0, 4)
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::set_base_power(
                Objects::This,
                Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent().subtype("Forest").you_control(),
                    ),
                    what: Aggregate::Count,
                },
                true,
            ),
        ));
    let s = Scenario::new()
        .permanent(P0, saucer)
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .counters(P0, &SAUCER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let saucer = s.find_on_battlefield_named(P0, "Test Saucer").unwrap();
    assert_eq!(pt(&s, saucer), (Some(1), Some(5)));
    let s = resolve_top(&activate(&s, P0, saucer, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, saucer), (Some(4), Some(5)), "3 Forests, +1/+1");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, saucer), (Some(1), Some(5)), "until end of turn");
}

/// Rule 613.4d: switching applies after every modification in 7c, even
/// one made after the switch (613.4d's examples).
#[test]
fn switching_power_and_toughness_is_applied_last() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[GIANT_GROWTH, TWISTED_IMAGE, FLEETING_FLIGHT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .library(P0, &[FOREST])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let t = vec![Target::Object(lions)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        t.clone(),
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, lions), (Some(5), Some(4)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTED_IMAGE,
        t.clone(),
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, lions), (Some(4), Some(5)), "switched");
    // A +1/+1 counter (7c) after the switch still applies before it: the
    // "unswitched" values are 6/5.
    let s = resolve_top(&cast(&s, P0, &FLEETING_FLIGHT, t, Payment::from_pool()));
    assert_eq!(pt(&s, lions), (Some(5), Some(6)));
}

/// Rules 613.8a-b: Blood Moon removes Urborg's ability (applying it would
/// change the existence of Urborg's effect), so Urborg's effect depends on
/// it and never applies, whatever the timestamps.
#[test]
fn blood_moon_turns_off_urborg_by_dependency() {
    for urborg_first in [true, false] {
        let order: Vec<OracleId> = if urborg_first {
            vec![URBORG_TOMB_OF_YAWGMOTH, BLOOD_MOON]
        } else {
            vec![BLOOD_MOON, URBORG_TOMB_OF_YAWGMOTH]
        };
        let s = Scenario::new()
            .battlefield(P0, &order)
            .battlefield(P0, &[FOREST])
            .build();
        let urborg = s.find_on_battlefield(P0, &URBORG_TOMB_OF_YAWGMOTH).unwrap();
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        let u = s.characteristics(urborg).unwrap();
        // Rule 305.7: a Mountain with only the Mountain's mana ability.
        assert_eq!(u.subtypes, vec!["Mountain".to_string()]);
        assert_eq!(u.abilities, vec![Ability::tap_for_mana(ManaType::Red)]);
        assert_eq!(
            s.characteristics(forest).unwrap().subtypes,
            vec!["Forest".to_string()],
            "Urborg's effect doesn't exist (urborg first: {urborg_first})"
        );
    }
}

/// Rule 613.8a: Urborg changes what Kormus Bell's effect applies to, so the
/// Bell's effect waits for Urborg's even though it has the earlier
/// timestamp: every land is a 1/1 black Swamp creature.
#[test]
fn kormus_bell_depends_on_urborg() {
    let s = Scenario::new()
        .battlefield(P0, &[KORMUS_BELL, URBORG_TOMB_OF_YAWGMOTH, FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let urborg = s.find_on_battlefield(P0, &URBORG_TOMB_OF_YAWGMOTH).unwrap();
    for land in [forest, urborg] {
        let c = s.characteristics(land).unwrap();
        assert!(c.is_creature() && c.is_land());
        assert_eq!(c.colors, vec![Color::Black]);
        assert_eq!(pt(&s, land), (Some(1), Some(1)));
    }
    // Rule 305.6: a Forest that's also a Swamp has both mana abilities.
    let abilities = s.abilities_of(forest);
    assert!(abilities.contains(&Ability::tap_for_mana(ManaType::Green)));
    assert!(abilities.contains(&Ability::tap_for_mana(ManaType::Black)));
}

/// Rule 613.9: "has flying" and "loses all abilities" don't depend on each
/// other, so the later one wins; the P/T parts apply in their own layers
/// (613.6): base 1/1 in 7b, then +4/+4 in 7c.
#[test]
fn timestamps_decide_between_gaining_and_losing_abilities() {
    for destiny_first in [true, false] {
        let mut sc = Scenario::new().battlefield(P0, &[SAVANNAH_LIONS]);
        sc = if destiny_first {
            sc.attached(P0, &ANGELIC_DESTINY, P0, &SAVANNAH_LIONS)
                .attached(P1, &EATEN_BY_PIRANHAS, P0, &SAVANNAH_LIONS)
        } else {
            sc.attached(P1, &EATEN_BY_PIRANHAS, P0, &SAVANNAH_LIONS)
                .attached(P0, &ANGELIC_DESTINY, P0, &SAVANNAH_LIONS)
        };
        let s = sc.build();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        assert_eq!(s.has_keyword(lions, Keyword::Flying), !destiny_first);
        assert_eq!(pt(&s, lions), (Some(5), Some(5)));
        let subtypes = s.characteristics(lions).unwrap().subtypes;
        assert_eq!(subtypes.contains(&"Angel".to_string()), !destiny_first);
    }
}

/// Rule 613.8a: "white creatures you control" in 7c sees a color set in
/// layer 5, and a static's filter sees types set in layer 4 (613.5): the
/// Bell makes a Swamp a creature, so "creatures you control get +1/+1"
/// applies to it.
#[test]
fn later_layers_see_earlier_layers() {
    let s = Scenario::new()
        .battlefield(P0, &[KORMUS_BELL, SWAMP, ANTHEM_OF_CHAMPIONS])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    assert_eq!(pt(&s, swamp), (Some(2), Some(2)));
}

/// Rule 613.7e: an Equipment gets a new timestamp as it becomes attached,
/// so its "has haste" now comes after the Aura's "loses all abilities".
#[test]
fn attaching_gives_a_new_timestamp() {
    let s = Scenario::new()
        .battlefield(P0, &[SWIFTFOOT_BOOTS, SAVANNAH_LIONS])
        .attached(P1, &EATEN_BY_PIRANHAS, P0, &SAVANNAH_LIONS)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let boots = s.find_on_battlefield(P0, &SWIFTFOOT_BOOTS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let equip = s
        .abilities_of(boots)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            boots,
            equip,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(lions, Keyword::Haste));
    assert!(s.has_keyword(lions, Keyword::Hexproof));
}

/// Rule 707.11: an effect that refers to a permanent by name ("Shivan Dragon
/// gets +1/+0") keeps tracking it after it changes names (Witness
/// Protection makes it "Legitimate Businessperson").
#[test]
fn an_effect_tracks_its_permanent_through_a_name_change() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[WITNESS_PROTECTION])
        .build();
    let dragon = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let pump = s
        .abilities_of(dragon)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, dragon, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(dragon), Some(6));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITNESS_PROTECTION,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(dragon).unwrap();
    assert_eq!(c.name, "Legitimate Businessperson");
    assert_eq!(s.power(dragon), Some(2), "base 1/1, still +1/+0");
}

/// Rule 613.7n: Rise from the Grave returns Repentant Vampire with
/// threshold: its own "is white" and the spell's "is black in addition"
/// start at once; its own static ability's effect is earlier, so the
/// result is white and black.
#[test]
fn an_objects_own_static_is_earlier_than_an_effect_it_enters_with() {
    let s = Scenario::new()
        .graveyard(P0, &[REPENTANT_VAMPIRE])
        .graveyard(P0, &[FOREST; 7])
        .hand(P0, &[RISE_FROM_THE_GRAVE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let vampire = s.find_in_graveyard(P0, &REPENTANT_VAMPIRE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RISE_FROM_THE_GRAVE,
        vec![Target::Object(vampire)],
        Payment::from_pool(),
    ));
    let vampire = s.find_on_battlefield(P0, &REPENTANT_VAMPIRE).unwrap();
    let mut colors = s.characteristics(vampire).unwrap().colors;
    colors.sort();
    assert_eq!(colors, vec![Color::White, Color::Black]);
}

/// Rule 613.7m: Ghostly Flicker returns Kormus Bell and Adaptive Automaton
/// at the same time; both have layer effects, so their controller orders
/// their timestamps.
#[test]
fn simultaneous_entries_get_timestamps_in_the_chosen_order() {
    let s = Scenario::new()
        .battlefield(P0, &[KORMUS_BELL, ADAPTIVE_AUTOMATON])
        .hand(P0, &[GHOSTLY_FLICKER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bell = s.find_on_battlefield(P0, &KORMUS_BELL).unwrap();
    let automaton = s.find_on_battlefield(P0, &ADAPTIVE_AUTOMATON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOSTLY_FLICKER,
        vec![Target::Object(bell), Target::Object(automaton)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderTimestamps { objects, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the timestamp order, got {:?}", s.pending);
    };
    assert_eq!(objects.len(), 2);
    let bell = s.find_on_battlefield(P0, &KORMUS_BELL).unwrap();
    let automaton = s.find_on_battlefield(P0, &ADAPTIVE_AUTOMATON).unwrap();
    for order in [vec![bell, automaton], vec![automaton, bell]] {
        let t = choose(&s, P0, order.clone());
        let ts = |id: ObjectId| t.object(id).unwrap().timestamp;
        assert!(ts(order[0]) < ts(order[1]));
    }
}

// ----- Type, supertype and ability changes ------------------------------------------------

fn zero_cost() -> Cost {
    Cost::Mana(ManaCost::parse("{0}").unwrap())
}

/// "{0}: [this] gets [changes] until end of turn", activated on itself.
fn changes_itself(name: &str, changes: CharacteristicChanges) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", &["Elf"], 2, 2).with_ability(
        Ability::activated(
            vec![zero_cost()],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(changes),
            ),
        ),
    )
}

fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(targets, effect)
}

/// Rules 702.73a / 604.3 / 613.3: changeling is a characteristic-defining
/// ability: the card is every creature type in every zone (and only
/// creature types), and a later layer-4 effect ("loses all creature types",
/// "is a Turtle") overrides it.
#[test]
fn changeling_is_every_creature_type_until_an_effect_changes_it() {
    let inversion = instant(
        "Test Inversion",
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_creature_types: true,
                ..Default::default()
            }),
        ),
    );
    let turtle = instant(
        "Test Turtle",
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_subtypes: Some(vec!["Turtle".into()]),
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[TAUREAN_MAULER, TAUREAN_MAULER])
        .hand(P0, &[TAUREAN_MAULER])
        .card_in_hand(P0, inversion)
        .card_in_hand(P0, turtle)
        .build();
    let in_hand = s.find_in_hand(P0, &TAUREAN_MAULER).unwrap();
    let hand_chars = s.characteristics(in_hand).unwrap();
    assert!(hand_chars.has_subtype("Elf") && hand_chars.has_subtype("Time Lord"));
    assert!(!hand_chars.has_subtype("Forest"), "no land type");
    let maulers = s.find_all_on_battlefield(P0, &TAUREAN_MAULER);
    assert!(
        s.characteristics(maulers[0])
            .unwrap()
            .has_subtype("Vampire")
    );

    let card = s.find_in_hand_named(P0, "Test Inversion").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(maulers[0])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let chars = s.characteristics(maulers[0]).unwrap();
    assert!(!chars.has_subtype("Vampire") && !chars.all_creature_types);
    assert!(chars.subtypes.is_empty(), "it lost Shapeshifter too");

    let card = s.find_in_hand_named(P0, "Test Turtle").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(maulers[1])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let chars = s.characteristics(maulers[1]).unwrap();
    assert!(chars.has_subtype("Turtle") && !chars.has_subtype("Vampire"));
}

/// Rules 604.3 / 613.3: "[This] is also a Cleric, Rogue, Warrior, and
/// Wizard" is a characteristic-defining ability adding those creature
/// types in every zone, before other layer-4 effects (which override it).
#[test]
fn is_also_creature_types_is_a_characteristic_defining_ability() {
    let paragon = || {
        CardDefinition::creature(
            OracleId::new("Test Paragon"),
            "Test Paragon",
            "{1}{G}",
            &["Elf"],
            3,
            2,
        )
        .with_ability(Ability::is_also_creature_types(&[
            "Cleric", "Rogue", "Warrior", "Wizard",
        ]))
    };
    let inversion = instant(
        "Test Inversion",
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_creature_types: true,
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, paragon())
        .card_in_graveyard(P0, paragon())
        .permanent(P0, paragon())
        .card_in_hand(P0, inversion)
        .build();
    let id = OracleId::new("Test Paragon");
    for obj in [
        s.find_in_hand(P0, &id).unwrap(),
        s.find_in_graveyard(P0, &id).unwrap(),
        s.find_on_battlefield(P0, &id).unwrap(),
    ] {
        let c = s.characteristics(obj).unwrap();
        for t in ["Elf", "Cleric", "Rogue", "Warrior", "Wizard"] {
            assert!(c.has_subtype(t), "{t}");
        }
        assert!(!c.has_subtype("Goblin"));
    }
    // A filter on a card in the graveyard sees them too.
    let gy = s.find_in_graveyard(P0, &id).unwrap();
    assert!(
        s.objects_matching(
            &ObjectFilter::card_in_graveyard().with(Predicate::Subtype(vec!["Wizard".into()])),
            P0,
            None
        )
        .contains(&gy)
    );
    let on_bf = s.find_on_battlefield(P0, &id).unwrap();
    let card = s.find_in_hand_named(P0, "Test Inversion").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(on_bf)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(on_bf).unwrap();
    assert!(!c.has_subtype("Wizard") && !c.has_subtype("Elf"));
}

/// Rule 205.3m: "gains all creature types" (an effect, not changeling:
/// the object doesn't gain a characteristic-defining ability, 604.3a).
#[test]
fn an_effect_makes_a_creature_every_creature_type() {
    let elf = changes_itself(
        "Test Mimic",
        CharacteristicChanges {
            all_creature_types: true,
            ..Default::default()
        },
    );
    let s = Scenario::new().permanent(P0, elf).build();
    let me = s.find_on_battlefield_named(P0, "Test Mimic").unwrap();
    assert!(!s.characteristics(me).unwrap().has_subtype("Goblin"));
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    let chars = s.characteristics(me).unwrap();
    assert!(chars.has_subtype("Goblin") && chars.has_subtype("Elf"));
    assert!(!chars.has_printed_keyword(Keyword::Changeling));
}

fn typed(name: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        types,
        1,
        1,
    )
}

/// Rules 611.3a / 613.4c: "each non-Human creature you control gets +1/+1
/// for each of its creature types, to a maximum of 10" (Diligent
/// Zookeeper): counted for each creature it affects, from its creature
/// types after layer 4 (205.3m: a changeling has them all).
#[test]
fn a_power_bonus_counted_for_each_creature_it_affects() {
    let s = Scenario::new()
        .battlefield(P0, &[DILIGENT_ZOOKEEPER])
        .permanent(P0, typed("elf warrior", &["Elf", "Warrior"]))
        .permanent(
            P0,
            typed("shapeshifter", &["Shapeshifter"]).with_keywords(&[Keyword::Changeling]),
        )
        .permanent(P0, typed("human rogue", &["Human", "Rogue"]))
        .permanent(
            P0,
            typed(
                "many",
                &[
                    "Elf",
                    "Goblin",
                    "Merfolk",
                    "Faerie",
                    "Giant",
                    "Kithkin",
                    "Treefolk",
                    "Elemental",
                    "Warrior",
                    "Rogue",
                    "Wizard",
                ],
            ),
        )
        .permanent(P1, typed("goblin", &["Goblin"]))
        .build();
    let named = |p, n| s.find_on_battlefield_named(p, n).unwrap();
    assert_eq!(pt(&s, named(P0, "elf warrior")), (Some(3), Some(3)));
    assert_eq!(
        pt(&s, named(P0, "many")),
        (Some(11), Some(11)),
        "at most 10"
    );
    // A changeling is a Human too.
    assert_eq!(pt(&s, named(P0, "shapeshifter")), (Some(1), Some(1)));
    assert_eq!(pt(&s, named(P0, "human rogue")), (Some(1), Some(1)));
    assert_eq!(pt(&s, named(P1, "goblin")), (Some(1), Some(1)));
}

/// Rule 205.3m: "the greatest number of creatures you control that have a
/// creature type in common" (White Lotus Tile): a changeling shares every
/// creature type.
#[test]
fn the_greatest_number_of_creatures_sharing_a_creature_type() {
    let s = Scenario::new()
        .battlefield(P0, &[WHITE_LOTUS_TILE])
        .permanent(P0, typed("elf warrior", &["Elf", "Warrior"]))
        .permanent(P0, typed("elf druid", &["Elf", "Druid"]))
        .permanent(P0, typed("goblin warrior", &["Goblin", "Warrior"]))
        .permanent(P0, typed("human", &["Human"]))
        .permanent(
            P0,
            typed("shapeshifter", &["Shapeshifter"]).with_keywords(&[Keyword::Changeling]),
        )
        .build();
    let tile = s.find_on_battlefield(P0, &WHITE_LOTUS_TILE).unwrap();
    let s = activate_for_mana(&s, P0, tile, 1, Payment::default(), ManaType::Green).unwrap();
    // Two Elves and the changeling (or two Warriors and the changeling).
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

/// Rule 205.4b: gaining a supertype keeps the object's types and other
/// supertypes; rule 613.1f / 113.10b: "loses [keyword]" removes every
/// instance of that keyword and nothing else.
#[test]
fn gaining_a_supertype_and_losing_a_keyword() {
    let me = changes_itself(
        "Test Hero",
        CharacteristicChanges {
            add_supertypes: vec![Supertype::Legendary],
            lose_keywords: vec![Keyword::Flying],
            ..Default::default()
        },
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Flying, Keyword::Trample]);
    let s = Scenario::new().permanent(P0, me).build();
    let me = s.find_on_battlefield_named(P0, "Test Hero").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    let chars = s.characteristics(me).unwrap();
    assert!(chars.is_legendary() && chars.supertypes.contains(&Supertype::Snow));
    assert_eq!(chars.subtypes, vec!["Elf".to_string()]);
    assert!(!s.has_keyword(me, Keyword::Flying));
    assert!(s.has_keyword(me, Keyword::Trample));
}

/// Rule 613.1f: "[this] has all activated abilities of all Elf cards in
/// your graveyard" (Thranduil, the Elvenking): the abilities they have
/// now, which it can activate like its own.
#[test]
fn has_all_activated_abilities_of_cards_in_your_graveyard() {
    let king = CardDefinition::creature(
        OracleId::new("test-king"),
        "Test King",
        "{5}",
        &["Elf"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        ObjectFilter::card_in_graveyard().subtype("Elf").you_own(),
        false,
    )));
    let s = Scenario::new()
        .permanent(P0, king)
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    let king = s.find_on_battlefield_named(P0, "Test King").unwrap();
    let mana = Ability::tap_for_mana(ManaType::Green);
    assert!(
        !s.characteristics(king).unwrap().abilities.contains(&mana),
        "not your graveyard"
    );
    let s = Scenario::new()
        .graveyard(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .add_to(&s);
    let chars = s.characteristics(king).unwrap();
    let index = chars
        .abilities
        .iter()
        .position(|a| *a == mana)
        .expect("gained");
    assert_eq!(chars.abilities.len(), 2, "only the Elf's ability");
    let s = activate_for_mana(&s, P0, king, index, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Rules 607.2 / 613.1f: "Choose a creature card exiled with [this]. [This]
/// has all activated and triggered abilities of the last chosen card"
/// (Koh, the Face Stealer): the source remembers the card its ability chose.
#[test]
fn has_the_abilities_of_the_last_chosen_card() {
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    let koh = CardDefinition::creature(OracleId::new("test-koh"), "Test Koh", "{6}", &[], 5, 5)
        .with_ability(Ability::activated(
            vec![zero_cost()],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::ExileWithSource(Objects::Target(0)),
        ))
        .with_ability(Ability::activated(
            vec![zero_cost()],
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: exiled().with_type(CardType::Creature),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::Remember(Objects::named("chosen")),
            ]),
        ))
        .with_ability(Ability::Static(StaticAbility::has_abilities_of(
            exiled().remembered_by_source(),
            true,
        )));
    let s = Scenario::new()
        .permanent(P0, koh)
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    let koh = s.find_on_battlefield_named(P0, "Test Koh").unwrap();
    let elves = s.find_in_graveyard(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            koh,
            0,
            vec![Target::Object(elves)],
            Payment::default(),
        )
        .unwrap(),
    );
    let mana = Ability::tap_for_mana(ManaType::Green);
    assert!(
        !s.characteristics(koh).unwrap().abilities.contains(&mana),
        "exiled, not chosen yet"
    );
    let mut s = resolve_top(&activate(&s, P0, koh, 1, vec![], Payment::default()).unwrap());
    if let Some(Decision::EffectChoice { .. }) = s.pending {
        let card = s.exile[0];
        s = choose(&s, P0, vec![card]);
    }
    assert!(s.characteristics(koh).unwrap().abilities.contains(&mana));
}

/// Rules 613.1f / 702.16: "[this] has each protection ability of [those
/// cards]": the protection is gained (and works: a black spell can't
/// target it), the cards' activated abilities aren't.
#[test]
fn gained_protection_abilities_only() {
    let mimic =
        CardDefinition::creature(OracleId::new("test-mimic"), "Test Mimic", "{3}", &[], 2, 2)
            .with_ability(Ability::Static(StaticAbility::has_protection_abilities_of(
                ObjectFilter::card_in_graveyard().you_own(),
            )));
    let gainer =
        CardDefinition::artifact(OracleId::new("test-gainer"), "Test Gainer", "{1}").with_ability(
            Ability::activated(vec![zero_cost()], vec![], Effect::gain_life(1)),
        );
    let s = Scenario::new()
        .permanent(P0, mimic)
        .card_in_graveyard(P0, gainer)
        .graveyard(P0, &[WHITE_KNIGHT])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let mimic = s.find_on_battlefield_named(P0, "Test Mimic").unwrap();
    let abilities = s.characteristics(mimic).unwrap().abilities.clone();
    assert!(
        abilities
            .iter()
            .any(|a| matches!(a, Ability::ProtectionFrom(_)))
    );
    assert!(!abilities.iter().any(|a| matches!(a, Ability::Activated(_))));
    assert!(
        try_cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(mimic)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from black"
    );
}

/// Rules 613.1f / 602.1 / 602.5b: "[this] has each activated ability of
/// [those cards]. You may activate each of those abilities only once each
/// turn" (Locus of Enlightenment): a keyword that is an activated ability
/// (station, 702.184 / 702.184a) is gained too, and each gained ability may be
/// activated once each turn.
#[test]
fn gained_activated_abilities_only_once_each_turn() {
    let locus = CardDefinition::artifact(OracleId::new("test-locus"), "Test Locus", "{3}")
        .with_ability(Ability::Static(
            StaticAbility::has_abilities_of(ObjectFilter::card_in_graveyard().you_own(), false)
                .activated_only_once_each_turn(),
        ));
    let gainer =
        CardDefinition::artifact(OracleId::new("test-gainer"), "Test Gainer", "{1}").with_ability(
            Ability::activated(vec![zero_cost()], vec![], Effect::gain_life(1)),
        );
    let station = CardDefinition::artifact(OracleId::new("test-station"), "Test Station", "{1}")
        .with_ability(Ability::station());
    let s = Scenario::new()
        .permanent(P0, locus)
        .card_in_graveyard(P0, gainer)
        .card_in_graveyard(P0, station)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let locus = s.find_on_battlefield_named(P0, "Test Locus").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let abilities = s.characteristics(locus).unwrap().abilities.clone();
    let activated: Vec<usize> = abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.once_per_turn))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        activated.len(),
        2,
        "both gained, once each turn: {abilities:?}"
    );
    let life = activated
        .iter()
        .copied()
        .find(|i| matches!(&abilities[*i], Ability::Activated(x) if x.costs == vec![zero_cost()]))
        .unwrap();
    let station = activated.iter().copied().find(|i| *i != life).unwrap();
    let s = resolve_top(&activate(&s, P0, locus, life, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(activate(&s, P0, locus, life, vec![], Payment::default()).is_err());
    // Station, gained as an activated ability: tap another creature.
    let tap = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, locus, station, vec![], tap(cub)).unwrap());
    assert_eq!(
        s.object(locus)
            .unwrap()
            .counters
            .get(&mechanics::station::charge()),
        Some(&2)
    );
    assert!(activate(&s, P0, locus, station, vec![], tap(bears)).is_err());
}

/// Rules 613.4b / 604.3a: a gained "its power and toughness are each equal
/// to ..." isn't a characteristic-defining ability: it sets them in layer
/// 7b by timestamp, so it overrides an earlier "base 1/1" (which it
/// wouldn't in 7a); "[its] base power is equal to ..." sets only power.
#[test]
fn gained_power_and_toughness_setting_abilities_apply_in_layer_7b() {
    let lands = Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::Count,
    };
    let hand = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_hand().you_control()),
        what: Aggregate::Count,
    };
    let bear = CardDefinition::creature(OracleId::new("test-bear"), "Test Bear", "{1}", &[], 2, 2)
        .with_ability(Ability::activated(
            vec![zero_cost()],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_base_pt: Some((1, 1)),
                    ..Default::default()
                }),
            ),
        ))
        .with_ability(Ability::activated(
            vec![zero_cost()],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::CharacteristicPowerToughness {
                    power: lands.clone(),
                    toughness: lands,
                }),
            ),
        ))
        .with_ability(Ability::activated(
            vec![zero_cost()],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::SetsBasePowerToughness {
                    power: Some(hand),
                    toughness: None,
                }),
            ),
        ));
    let s = Scenario::new()
        .permanent(P0, bear)
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield_named(P0, "Test Bear").unwrap();
    let s = resolve_top(&activate(&s, P0, bear, 0, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, bear), (Some(1), Some(1)));
    let s = resolve_top(&activate(&s, P0, bear, 1, vec![], Payment::default()).unwrap());
    assert_eq!(
        pt(&s, bear),
        (Some(3), Some(3)),
        "three lands, later timestamp"
    );
    let s = resolve_top(&activate(&s, P0, bear, 2, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, bear), (Some(5), Some(3)), "five cards in hand");
}

/// Rule 613.1d: "loses all land types": its land types go (and with them
/// a basic land type's mana ability, 305.6); its other subtypes stay.
#[test]
fn a_land_that_loses_all_land_types_loses_their_mana_abilities() {
    let moon = CardDefinition::enchantment(OracleId::new("test-moon"), "Test Moon", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                lose_all_land_types: true,
                ..Default::default()
            },
        }));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, moon)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let c = s.characteristics(forest).unwrap();
    assert!(c.subtypes.is_empty());
    assert!(c.abilities.is_empty(), "no Forest, no {{T}}: Add {{G}}");
    assert!(c.types.contains(&CardType::Land));
}

/// Rules 305.7 / 614.12a: "As this Aura enters, choose a basic land type.
/// Enchanted land is the chosen type" (Convincing Mirage): the land's land
/// types are set to it, so it loses its old ones and their mana abilities.
#[test]
fn enchanted_land_is_the_chosen_basic_land_type() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[CONVINCING_MIRAGE])
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONVINCING_MIRAGE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Swamp");
    let c = s.characteristics(forest).unwrap();
    assert_eq!(c.subtypes, vec!["Swamp".to_string()]);
    assert_eq!(c.abilities, vec![Ability::tap_for_mana(ManaType::Black)]);
}

fn trinket(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(name), name, cost)
}

/// Rules 613.4b / 611.3a: "each noncreature artifact is an artifact
/// creature with power and toughness each equal to its mana value" (March
/// of the Machines): base power and toughness computed for each artifact,
/// which stays affected after it becomes a creature (613.6).
#[test]
fn base_power_and_toughness_equal_to_each_ones_mana_value() {
    let mv = Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    let march = CardDefinition::enchantment(OracleId::new("test-march"), "Test March", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .not_type(CardType::Creature),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt_amounts: Some((mv.clone(), mv)),
                ..Default::default()
            },
        }));
    let s = Scenario::new()
        .permanent(P0, march)
        .permanent(P0, trinket("Three", "{3}"))
        .permanent(P1, trinket("One", "{1}"))
        .build();
    let three = s.find_on_battlefield_named(P0, "Three").unwrap();
    let one = s.find_on_battlefield_named(P1, "One").unwrap();
    assert!(s.is_creature(three));
    assert_eq!(pt(&s, three), (Some(3), Some(3)));
    assert_eq!(pt(&s, one), (Some(1), Some(1)));
}

/// Rules 611.3a / 613.4b: "as long as enchanted artifact isn't a creature,
/// it's an artifact creature with power and toughness each equal to its
/// mana value" (Animate Artifact): the condition is about the artifact
/// without the Aura's own effect, so it doesn't turn itself off.
#[test]
fn animate_artifact_condition_ignores_its_own_effect() {
    let mv = Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    let animate = CardDefinition::enchantment(OracleId::new("test-animate"), "Test Animate", "{0}")
        .with_subtypes(&["Aura"])
        .with_ability(Ability::Enchant(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        ))
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::permanent().not_type(CardType::Creature),
            },
            ability: Box::new(StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt_amounts: Some((mv.clone(), mv)),
                    ..Default::default()
                },
            }),
        }));
    let s = Scenario::new()
        .permanent(P0, trinket("Four", "{4}"))
        .card_in_hand(P0, animate)
        .build();
    let four = s.find_on_battlefield_named(P0, "Four").unwrap();
    let card = s.find_in_hand_named(P0, "Test Animate").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(four)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.is_creature(four));
    assert_eq!(pt(&s, four), (Some(4), Some(4)));
}

/// Rules 613.1f / 113.6 / 607.1: "creatures you control with +1/+1 counters
/// on them have all activated abilities of [cards in your graveyard]" (the
/// shape of Agatha's Soul Cauldron): the filters are judged for the
/// source's controller with the source as "this", only the matching
/// creatures gain the abilities, the source doesn't, and a gained
/// ability's "this creature" is the creature that has it.
#[test]
fn abilities_of_other_objects_given_to_matching_creatures() {
    let giver = CardDefinition::artifact(OracleId::new("test-giver"), "Test Giver", "{2}")
        .with_ability(Ability::Static(
            StaticAbility::has_abilities_of(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
                false,
            )
            .given_to(
                ObjectFilter::creature()
                    .you_control()
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
        ));
    let s = Scenario::new()
        .permanent(P0, giver)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &[CARRION_ANTS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giver = s.find_on_battlefield_named(P0, "Test Giver").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let activated = |id| {
        s.abilities_of(id)
            .iter()
            .filter(|a| matches!(a, Ability::Activated(_)))
            .count()
    };
    assert_eq!(activated(cub), 1);
    assert_eq!(activated(bears), 0, "no counter");
    assert_eq!(activated(elves), 1, "not yours: only its own");
    assert_eq!(activated(giver), 0, "not the source");
    let pump = ability_index(&s, cub, "+1/+1");
    let s = resolve_top(&activate(&s, P0, cub, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(4), "2/2 with a counter, then +1/+1");
}

/// A creature whose activated ability makes it gain "Other creatures you
/// control have indestructible" until end of turn.
fn test_rallier() -> CardDefinition {
    const RALLIER: OracleId = OracleId::from_static("test-rallier");
    CardDefinition::creature(RALLIER, "Test Rallier", "{1}{W}", &["Human"], 2, 2).with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::grant(
                    ObjectFilter::creature().you_control().other(),
                    Keyword::Indestructible,
                ),
            ),
        ),
    )
}

/// Rules 613.1f / 611.3a: a static ability an object gained through a
/// resolved effect applies to the other objects it names, whichever object
/// is asked about first (the layer memo must not keep what another object
/// was computed to be while the gainer's own layers were half applied).
#[test]
fn a_gained_static_ability_reaches_others_whatever_is_asked_first() {
    for gainer_first in [true, false] {
        let s = Scenario::new()
            .permanent(P0, test_rallier())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build();
        let rallier = s.find_on_battlefield_named(P0, "Test Rallier").unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&activate(&s, P0, rallier, 0, vec![], Payment::default()).unwrap());
        if gainer_first {
            assert!(!s.has_keyword(rallier, Keyword::Indestructible));
        }
        assert!(
            s.has_keyword(bears, Keyword::Indestructible),
            "gainer asked first: {gainer_first}"
        );
        assert!(!s.has_keyword(rallier, Keyword::Indestructible));
    }
}

/// Rules 613.1f / 613.4c / 611.3a: one object gains (layer 6) "Other
/// creatures you control have flying"; another's "as long as this has
/// flying, other creatures you control get +1/+1" then holds in layer 7c,
/// for the first one too, whichever is asked about first.
#[test]
fn an_ability_gained_in_layer_6_is_seen_by_later_layers_of_others_whatever_is_asked_first() {
    const LIFTER: OracleId = OracleId::from_static("test-lifter");
    const WINGLORD: OracleId = OracleId::from_static("test-winglord");
    let lifter = CardDefinition::creature(LIFTER, "Test Lifter", "{1}{U}", &["Human"], 2, 2)
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::grant(
                    ObjectFilter::creature().you_control().other(),
                    Keyword::Flying,
                ),
            ),
        ));
    let winglord = CardDefinition::creature(WINGLORD, "Test Winglord", "{1}{W}", &["Bird"], 1, 1)
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            },
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::creature().you_control().other(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ));
    for lifter_first in [true, false] {
        let s = Scenario::new()
            .permanent(P0, lifter.clone())
            .permanent(P0, winglord.clone())
            .build();
        let l = s.find_on_battlefield_named(P0, "Test Lifter").unwrap();
        let w = s.find_on_battlefield_named(P0, "Test Winglord").unwrap();
        let s = resolve_top(&activate(&s, P0, l, 0, vec![], Payment::default()).unwrap());
        if lifter_first {
            assert_eq!(s.power(l), Some(3), "lifter asked first");
        }
        assert!(s.has_keyword(w, Keyword::Flying));
        assert_eq!(s.power(w), Some(1));
        assert_eq!(s.power(l), Some(3), "lifter first: {lifter_first}");
    }
}

/// Rules 613.2a / 707.2c: a creature that is a copy of a lord through an
/// Aura's static copy effect has the lord's static abilities, which apply
/// to the other objects they name (here P0's Savannah Lions, a Cat).
#[test]
fn a_creature_copying_a_lord_through_an_aura_is_a_lord() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[REGAL_CARACAL])
        .hand(P0, &[METAMORPHIC_ALTERATION])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let caracal = s.find_on_battlefield(P1, &REGAL_CARACAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &METAMORPHIC_ALTERATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![caracal]);
    assert_eq!(s.characteristics(bears).unwrap().name, "Regal Caracal");
    assert_eq!(s.power(lions), Some(3), "2/1 Cat, +1/+1 from the copy");
    assert!(s.has_keyword(lions, Keyword::Lifelink));
}

/// Rules 613.1f / 613.7a / 611.3a: a static ability an object gains in
/// layer 6 that gives the object itself an ability applies in layer 6 too
/// (after the effect that granted it), unconditional or "as long as".
#[test]
fn a_gained_static_ability_that_grants_its_object_an_ability_applies() {
    const SPARRER: OracleId = OracleId::from_static("test-sparrer");
    let gains = |ability: Ability| Effect::gain_ability(Objects::This, ability);
    let sparrer = CardDefinition::creature(SPARRER, "Test Sparrer", "{1}{R}", &["Human"], 2, 2)
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            gains(Ability::grant(
                ObjectFilter::attached_self(),
                Keyword::FirstStrike,
            )),
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            gains(Ability::as_long_as(
                Condition::YourTurn,
                StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(Ability::Keyword(Keyword::Trample)),
                },
            )),
        ));
    let s = Scenario::new().permanent(P0, sparrer).build();
    let id = s.find_on_battlefield_named(P0, "Test Sparrer").unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    let s = resolve_top(&activate(&s, P0, id, 1, vec![], Payment::default()).unwrap());
    assert!(
        s.has_keyword(id, Keyword::Trample),
        "during its controller's turn"
    );
}

/// Rules 613.1 / 611.3a: an "as long as you control N or more creatures"
/// static (Jetmir's three) is judged while the layers apply, counting
/// creatures, whose characteristics come from the same layers. Each layer
/// applies to every object before the next one, so the count needs only
/// what layers 4-5 decide (types), which the abilities and power Jetmir's
/// effects change later don't touch: each permanent is worked out once,
/// plus at most once more for its types alone. (Were each one's later
/// layers to throw away what had been computed from it, the work would
/// double with each creature.) Counted in computations, not time, so the bound is
/// the same on any machine and in any build.
#[test]
fn a_creature_count_condition_does_not_recompute_the_board_for_each_creature() {
    let mut cards = vec![JETMIR_NEXUS_OF_REVELS];
    cards.extend(vec![GRIZZLY_BEARS; 13]);
    let s = Scenario::new()
        .battlefield(P0, &cards)
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .build();
    let permanents = s.battlefield.len() as u64;
    let before = GameState::layer_computations();
    let view: Vec<_> = s.with_layers(|| {
        s.battlefield
            .iter()
            .map(|id| {
                let c = s.characteristics_arc(*id).unwrap();
                (c.abilities.len(), s.power(*id), s.toughness(*id))
            })
            .collect()
    });
    let work = GameState::layer_computations() - before;
    assert!(
        work <= 2 * permanents,
        "{work} layer computations for {permanents} permanents"
    );
    assert_eq!(view.len(), permanents as usize);
    for bear in s.find_all_on_battlefield(P0, &GRIZZLY_BEARS) {
        assert_eq!(s.power(bear), Some(5), "fourteen creatures: +3/+0");
        assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    }
}

/// Rules 611.3a / 613.1d: permanents whose own types depend on how many
/// permanents like them there are ("as long as you control eight or more
/// permanents named X, this is a creature"; metalcraft), all judged in
/// layer 4. Working one out asks about the others, which ask about the
/// rest: the work must not multiply with each one.
#[test]
fn permanents_that_count_each_other_do_not_multiply_the_work() {
    let counting = |filter: ObjectFilter| {
        CardDefinition::artifact(OracleId::new("test-fleet"), "Test Fleet", "{2}")
            .with_pt(4, 4)
            .with_ability(Ability::as_long_as(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(filter.you_control()),
                        what: Aggregate::Count,
                    },
                    n: 8,
                },
                StaticAbility::SetCharacteristics {
                    filter: ObjectFilter::attached_self(),
                    changes: CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        ..Default::default()
                    },
                },
            ))
    };
    for filter in [
        ObjectFilter::permanent().named("Test Fleet"),
        ObjectFilter::permanent().with_type(CardType::Artifact),
    ] {
        for (count, creatures) in [(5, false), (6, false), (7, false), (8, true)] {
            let mut s = Scenario::new();
            for _ in 0..count {
                s = s.permanent(P0, counting(filter.clone()));
            }
            let s = s.build();
            let before = GameState::layer_computations();
            let all = s.with_layers(|| {
                s.battlefield
                    .iter()
                    .filter(|id| s.is_creature(**id))
                    .count()
            });
            let work = GameState::layer_computations() - before;
            assert_eq!(all, if creatures { count } else { 0 });
            assert!(work <= 2 * count as u64, "{work} computations for {count}");
        }
    }
}

/// Rules 613.1d / 201.2a: a filter about names and card types goes by what
/// the effects in play make them: a renamed permanent is no longer "named
/// X", one that lost its types no longer an artifact, one that gained a
/// type is a creature.
#[test]
fn name_and_type_filters_see_the_effects_that_change_them() {
    let changer = |changes: CharacteristicChanges| {
        CardDefinition::enchantment(OracleId::new("test-changer"), "Test Changer", "{1}")
            .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
                filter: ObjectFilter::permanent().named("Sol Ring"),
                changes,
            }))
    };
    let count = |changes: Option<CharacteristicChanges>| {
        let mut s = Scenario::new().battlefield(P0, &[SOL_RING]);
        if let Some(changes) = changes {
            s = s.permanent(P0, changer(changes));
        }
        let s = s.build();
        let of = |filter: ObjectFilter| {
            let amount = Amount::Aggregate {
                over: Objects::Matching(filter),
                what: Aggregate::Count,
            };
            s.evaluate_amount(&amount, P0, None)
        };
        (
            of(ObjectFilter::permanent().named("Sol Ring")),
            of(ObjectFilter::permanent().with_type(CardType::Artifact)),
            of(ObjectFilter::creature()),
        )
    };
    assert_eq!(count(None), (1, 1, 0));
    let changes = CharacteristicChanges::default;
    let renamed = CharacteristicChanges {
        set_name: Some("Lead Ring".to_string()),
        ..changes()
    };
    assert_eq!(count(Some(renamed)), (0, 1, 0));
    let animated = CharacteristicChanges {
        add_types: vec![CardType::Creature],
        ..changes()
    };
    assert_eq!(count(Some(animated)), (1, 1, 1));
    let creature_only = CharacteristicChanges {
        set_types: Some(vec![CardType::Creature]),
        ..changes()
    };
    assert_eq!(count(Some(creature_only)), (1, 0, 1));
}

/// Rules 613.1f / 606.2: "has all loyalty abilities of all other
/// planeswalkers on the battlefield": only the loyalty abilities (not a
/// planeswalker's other activated abilities); two such planeswalkers each
/// have the other's, once each (606.3: a duplicate changes nothing).
#[test]
fn has_all_loyalty_abilities_of_other_planeswalkers() {
    let walker = |id: &str, name: &str| {
        CardDefinition::planeswalker(OracleId::new(id), name, "{0}", "Bolas", 4).with_ability(
            Ability::Static(StaticAbility::has_loyalty_abilities_of(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .other(),
            )),
        )
    };
    let jace = test_jace()
        .with_ability(Ability::loyalty(1, vec![], Effect::draw(1)).with_text("+1: Draw a card."))
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
                .with_text("{T}: You gain 1 life."),
        );
    let a = walker("test-dragon-a", "Dragon A")
        .with_ability(Ability::loyalty(-2, vec![], Effect::gain_life(2)).with_text("−2: Gain 2."));
    let b = walker("test-dragon-b", "Dragon B")
        .with_ability(Ability::loyalty(-3, vec![], Effect::gain_life(3)).with_text("−3: Gain 3."));
    let s = Scenario::new()
        .permanent(P0, a)
        .permanent(P1, b)
        .permanent(P1, jace)
        .build();
    let texts = |name: &str| -> Vec<String> {
        let id = s
            .find_on_battlefield_named(P0, name)
            .or_else(|| s.find_on_battlefield_named(P1, name))
            .unwrap();
        let mut t: Vec<String> = queries::abilities(&s, id, None)
            .into_iter()
            .filter_map(|a| a.text)
            .collect();
        t.sort();
        t
    };
    assert_eq!(
        texts("Dragon A"),
        ["+1: Draw a card.", "−2: Gain 2.", "−3: Gain 3."]
    );
    assert_eq!(
        texts("Dragon B"),
        ["+1: Draw a card.", "−2: Gain 2.", "−3: Gain 3."]
    );
}

/// Rules 305.7 / 205.1a / 613.1d / 611.2c: "becomes the basic land type of
/// your choice in addition to its other types": the type chosen as the
/// effect resolves is added (and its intrinsic mana ability, 305.6); the
/// land keeps its other land types and its rules-text abilities.
#[test]
fn rule_305_7_a_basic_land_type_in_addition_to_its_other_types() {
    let wastes = CardDefinition::land(OracleId::new("test-dry-land"), "Dry Land")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless));
    let compass = CardDefinition::artifact(OracleId::new("test-compass"), "Compass", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::seq(vec![
                    Effect::ChooseBasicLandType,
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_chosen_type: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("{T}: Do it."),
        );
    let s = Scenario::new()
        .permanent(P0, compass)
        .permanent(P0, wastes)
        .build();
    let compass = s.find_on_battlefield_named(P0, "Compass").unwrap();
    let land = s.find_on_battlefield_named(P0, "Dry Land").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            compass,
            0,
            vec![Target::Object(land)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = name(&s, P0, "Island");
    let c = s.characteristics(land).unwrap();
    assert!(c.subtypes.iter().any(|t| t == "Island"));
    assert!(
        c.subtypes.iter().any(|t| t == "Desert"),
        "keeps its other types"
    );
    assert!(
        c.abilities
            .contains(&Ability::tap_for_mana(ManaType::Colorless))
    );
    assert!(c.abilities.contains(&Ability::tap_for_mana(ManaType::Blue)));
    let s = advance_until(&s, |s| s.turn.number == 2);
    let c = s.characteristics(land).unwrap();
    assert!(
        !c.subtypes.iter().any(|t| t == "Island"),
        "until end of turn"
    );
}

/// Rules 613.1f / 605.1a / 614.12: "all lands lose all abilities except
/// mana abilities": a land keeps "{T}: Add ..." and loses its other
/// abilities, including, for a land entering, "this land enters tapped"
/// and "when this land enters" (it enters as it would exist on the
/// battlefield).
#[test]
fn rule_613_1f_lands_lose_all_abilities_except_mana_abilities() {
    let sun = CardDefinition::enchantment(OracleId::new("test-sun"), "Sun", "{0}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                keep_mana_abilities: true,
                ..Default::default()
            },
        }),
    );
    let gate = CardDefinition::land(OracleId::new("test-gate"), "Slow Gate")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::gain_life(1)).with_text("When it enters, do it."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(5))
                .with_text("{T}: Do it."),
        );
    let s = Scenario::new()
        .permanent(P0, sun)
        .card_in_hand(P0, gate)
        .build();
    let card = s.find_in_hand_named(P0, "Slow Gate").unwrap();
    let s = act(&s, GameAction::play_land(P0, card).build());
    let gate = s.find_on_battlefield_named(P0, "Slow Gate").unwrap();
    assert!(!s.object(gate).unwrap().tapped, "doesn't enter tapped");
    assert!(s.stack.is_empty(), "no enters trigger");
    let c = s.characteristics(gate).unwrap();
    assert_eq!(c.abilities, vec![Ability::tap_for_mana(ManaType::Red)]);
}

/// Rules 205.4 / 613.1d: "target snow permanent isn't snow until end of
/// turn" (Thermal Flux): only the supertype goes; the card types,
/// subtypes and other supertypes stay, and it comes back at end of turn.
#[test]
fn rule_205_4_a_permanent_loses_a_supertype() {
    let land = CardDefinition::land(OracleId::new("test-snow-shrine"), "Test Snow Shrine")
        .with_supertype(Supertype::Snow)
        .legendary();
    let flux = CardDefinition::instant(OracleId::new("test-unsnow"), "Test Unsnow", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().supertype(Supertype::Snow),
        )],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_supertypes: vec![Supertype::Snow],
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, land)
        .card_in_hand(P0, flux)
        .build();
    let land = s.find_on_battlefield_named(P0, "Test Snow Shrine").unwrap();
    let card = s.find_in_hand_named(P0, "Test Unsnow").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(land)], Payment::default()).unwrap(),
    );
    let chars = s.characteristics_arc(land).unwrap();
    assert_eq!(chars.supertypes, vec![Supertype::Legendary]);
    assert!(chars.types.contains(&CardType::Land));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(
        s.characteristics_arc(land)
            .unwrap()
            .supertypes
            .contains(&Supertype::Snow)
    );
}

/// Rules 611.2d / 608.2h: "target land becomes an X/X creature, where X is
/// the number of creatures you control": X is counted once, as the ability
/// resolves, for the ability's controller; not again as creatures come and
/// go. (A static ability's keeps counting, 611.3a.)
#[test]
fn a_resolving_effects_base_power_is_counted_once() {
    let count = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::Count,
    };
    let animate = CardDefinition::instant(OracleId::new("test-animate-land"), "Animate", "{0}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt_amounts: Some((count(), count())),
                    ..Default::default()
                }),
            ),
        );
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
        .battlefield(P1, &[FOREST])
        .card_in_hand(P0, animate)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Animate").unwrap();
    let target = vec![Target::Object(forest)];
    let s = resolve_top(&cast_from(&s, P0, card, target, Payment::default()).unwrap());
    assert_eq!(pt(&s, forest), (Some(2), Some(2)));
    let target = vec![Target::Object(lions)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, target, Payment::from_pool()));
    assert_eq!(pt(&s, forest), (Some(2), Some(2)));
}

/// Rule 613.6: an effect that started to apply in one layer applies to the
/// same set of objects in the later ones: "red creatures are artifacts with
/// base power and toughness 5/5" gives an object that only became red in
/// layer 5 neither part.
#[test]
fn an_effect_that_started_to_apply_takes_no_new_objects_in_later_layers() {
    let red = |filter: ObjectFilter, changes: CharacteristicChanges| {
        CardDefinition::enchantment(OracleId::new("test-paint"), "Test Paint", "{1}").with_ability(
            Ability::Static(StaticAbility::SetCharacteristics { filter, changes }),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRAY_OGRE])
        .permanent(
            P0,
            red(
                ObjectFilter::creature().color(Color::Red),
                CharacteristicChanges {
                    add_types: vec![CardType::Artifact],
                    set_base_pt: Some((5, 5)),
                    ..Default::default()
                },
            ),
        )
        .permanent(
            P0,
            red(
                ObjectFilter::creature().color(Color::Green),
                CharacteristicChanges {
                    set_colors: Some(vec![Color::Red]),
                    ..Default::default()
                },
            ),
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let artifact = |id| {
        s.characteristics_arc(id)
            .unwrap()
            .has_type(CardType::Artifact)
    };
    assert_eq!(s.characteristics_arc(bears).unwrap().colors, [Color::Red]);
    assert!(artifact(ogre) && !artifact(bears));
    assert_eq!(pt(&s, ogre), (Some(5), Some(5)));
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
}

/// Rules 611.3a / 613.1: a static ability is judged as its layer begins,
/// whichever object is asked about first: "as long as enchanted artifact
/// isn't a creature, it's a creature" makes it one.
#[test]
fn the_answer_does_not_depend_on_which_object_is_asked_about_first() {
    let animate = CardDefinition::enchantment(OracleId::new("test-rouse"), "Test Rouse", "{0}")
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::Matches {
                what: Objects::Matching(ObjectFilter::permanent().with_type(CardType::Artifact)),
                filter: ObjectFilter::permanent().not_type(CardType::Creature),
            },
            ability: Box::new(StaticAbility::SetCharacteristics {
                filter: ObjectFilter::permanent().with_type(CardType::Artifact),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((3, 3)),
                    ..Default::default()
                },
            }),
        }));
    let s = Scenario::new()
        .permanent(P0, trinket("Idol", "{2}"))
        .permanent(P0, animate)
        .build();
    let idol = s.find_on_battlefield_named(P0, "Idol").unwrap();
    let rouse = s.find_on_battlefield_named(P0, "Test Rouse").unwrap();
    for order in [[idol, rouse], [rouse, idol]] {
        s.with_layers(|| {
            for id in order {
                s.characteristics_arc(id);
            }
            assert!(s.is_creature(idol), "asked about {order:?}");
            assert_eq!(pt(&s, idol), (Some(3), Some(3)));
        });
    }
}

/// Rule 611.3a: characteristics hold until something they come from
/// changes: casting and resolving a spell that changes none works out next
/// to nothing again, whatever lords and counting creatures are around.
#[test]
fn a_spell_that_changes_no_characteristics_recomputes_next_to_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_ARCHDRUID, LLANOWAR_ELVES, SERRA_ANGEL])
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let powers =
        |s: &GameState| -> Vec<_> { s.battlefield.iter().map(|id| s.power(*id)).collect() };
    let before = powers(&s);
    let work = GameState::layer_computations();
    let target = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, target, Payment::from_pool()));
    assert_eq!(powers(&s), before);
    let work = GameState::layer_computations() - work;
    assert!(work <= 2, "{work} objects worked out again");
}

/// Rules 611.3a / 700.1: a creature that counts what entered this turn is
/// worked out again as something enters, and not for everything else that
/// happens; as many as it counts by then are what it has.
#[test]
fn counting_what_entered_this_turn_waits_for_something_to_enter() {
    let guest =
        CardDefinition::creature(OracleId::new("test-guest"), "Test Guest", "{1}", &[], 1, 1)
            .with_ability(Ability::as_long_as(
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::Entered)
                            .with(EventPredicate::Player(Who::You))
                            .with(EventPredicate::Object(ObjectFilter::permanent())),
                        window: Window::ThisTurn,
                    },
                    n: 2,
                },
                StaticAbility::ModifyPowerToughness {
                    filter: ObjectFilter::attached_self(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            ));
    let s = Scenario::new()
        .permanent(P0, guest)
        .battlefield(P0, &[LLANOWAR_ELVES, SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST; 4])
        .step(Step::DeclareAttackers)
        .build();
    let guest = s.find_on_battlefield_named(P0, "Test Guest").unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(guest), Some(1));
    let work = GameState::layer_computations();
    let s = attack(&s, P0, &[angel], P1);
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    assert_eq!((s.player(P1).life, s.power(guest)), (16, Some(1)));
    let work = GameState::layer_computations() - work;
    assert!(work <= 2, "{work} objects worked out again");
    for power in [1, 2] {
        let forests = s.find_all_on_battlefield(P0, &FOREST);
        let untapped = |id: &ObjectId| !s.object(*id).unwrap().tapped;
        let lands: Vec<ObjectId> = forests.into_iter().filter(untapped).take(2).collect();
        s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&lands)));
        assert_eq!(s.power(guest), Some(power));
    }
}

/// "This has the power, toughness and creature types of the last creature
/// card exiled with it, and it's still a Shapeshifter" (rules 607.2,
/// 613.1d, 613.4b): the types as they are now, and nothing once the card is
/// gone; a card exiled with it that's no creature card doesn't count.
#[test]
fn the_characteristics_of_the_last_creature_card_exiled_with_it() {
    let last = || ObjectFilter::card_in_exile().last_creature_card_exiled_with_source();
    let its = |what: Quantity| Amount::Quantity {
        of: Objects::Matching(last()),
        what,
    };
    let while_exiled = |ability: StaticAbility| {
        Ability::Static(StaticAbility::Conditional {
            condition: Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(last()),
                    what: Aggregate::Count,
                },
                n: 1,
            },
            ability: Box::new(ability),
        })
    };
    let eater = CardDefinition::creature(
        OracleId::new("test-eater"),
        "Eater",
        "{0}",
        &["Shapeshifter"],
        2,
        4,
    )
    .with_ability(while_exiled(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached_self(),
        changes: CharacteristicChanges {
            set_base_pt_amounts: Some((its(Quantity::Power), its(Quantity::Toughness))),
            add_creature_types_of: Some(Box::new(last())),
            ..CharacteristicChanges::default()
        },
    }))
    .with_ability(Ability::activated(
        vec![],
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::ExileWithSource(Objects::Target(0)),
    ));
    let all_types = CardDefinition::creature(OracleId::new("all"), "All", "{0}", &[], 1, 1)
        .with_keywords(&[Keyword::Changeling]);
    let s = Scenario::new()
        .permanent(P0, eater)
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .card_in_graveyard(P0, all_types)
        .build();
    let id = s.find_on_battlefield_named(P0, "Eater").unwrap();
    let eat = |s: &GameState, card: ObjectId| {
        let s = activate(s, P0, id, 1, vec![Target::Object(card)], Payment::default());
        resolve_top(&s.unwrap())
    };
    let is = |s: &GameState| {
        let c = s.characteristics(id).unwrap();
        let types = ["Shapeshifter", "Bear", "Goblin"].map(|t| c.has_subtype(t));
        ((s.power(id).unwrap(), s.toughness(id).unwrap()), types)
    };
    assert_eq!(is(&s), ((2, 4), [true, false, false]));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = eat(&s, bears);
    assert_eq!(is(&s), ((2, 2), [true, true, false]));
    let s = eat(&s, forest);
    assert_eq!(is(&s), ((2, 2), [true, true, false]));
    let s = eat(&s, s.player(P0).graveyard[0]);
    assert_eq!(is(&s), ((1, 1), [true, true, true]));
}

/// "As long as a card exiled with this has flying, this has flying. The same
/// is true for ... landwalk [and] protection" (rules 702.14c, 702.16a).
#[test]
fn landwalk_and_protection_among_the_abilities_of_other_cards() {
    let dead = |name: &str, ability: Ability| {
        CardDefinition::creature(OracleId::new(name), name, "{0}", &[], 1, 1).with_ability(ability)
    };
    let mask = CardDefinition::creature(OracleId::new("mask"), "Mask", "{0}", &[], 5, 5)
        .with_ability(Ability::Static(
            StaticAbility::has_keyword_abilities_of(
                ObjectFilter::card_in_graveyard(),
                &[Keyword::Flying],
            )
            .and_landwalk_and_protection(),
        ));
    let s = Scenario::new()
        .permanent(P0, mask)
        .card_in_graveyard(P0, dead("walker", Ability::Keyword(Keyword::Swampwalk)))
        .card_in_graveyard(P0, dead("trampler", Ability::Keyword(Keyword::Trample)))
        .build();
    let id = s.find_on_battlefield_named(P0, "Mask").unwrap();
    let has = |k| s.has_keyword(id, k);
    assert_eq!(
        [Keyword::Swampwalk, Keyword::Trample, Keyword::Flying].map(has),
        [true, false, false]
    );
}

/// Rules 611.3a / 613.4c: "-0/-Y, where Y is 3 or enchanted creature's
/// toughness minus 1, whichever is smaller" reads the toughness as it is
/// where the effect applies, never after itself: a 2/2 becomes 2/1, a 4/4
/// (with counters) 4/1, a 5/5 5/2, and it stays so.
#[test]
fn an_amount_reading_the_affected_creatures_toughness() {
    let toughness = Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::Toughness,
    };
    let smaller = Amount::Min(vec![3.into(), Amount::Plus(Box::new(toughness), -1)]);
    let shrinker = CardDefinition::artifact(OracleId::new("test-shrinker"), "Test Shrinker", "{0}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature(),
            power: 0.into(),
            toughness: Amount::Minus(Box::new(0.into()), Box::new(smaller)),
        }));
    for (counters, expected) in [(0, 1), (2, 1), (3, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, counters)
            .permanent(P0, shrinker.clone())
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        assert_eq!(pt(&s, bear).1, Some(expected), "with {counters} counters");
        let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
        assert_eq!(pt(&s, bear).1, Some(expected));
    }
}

/// Rules 208.4b / 613.4: base toughness is what the effects setting it
/// leave, before counters and other changes: "its base power or toughness
/// is 1", and a number read from it.
#[test]
fn rule_208_4b_base_toughness() {
    let that = |what| Amount::Quantity {
        of: Objects::Target(0),
        what,
    };
    let spell = CardDefinition::instant(OracleId::new("test-base"), "Test Base", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: that(Quantity::BaseToughness),
            },
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature().with(Predicate::Not(Box::new(
                    Predicate::AmountForItAtLeast {
                        amount: Box::new(Amount::Quantity {
                            of: Objects::Affected,
                            what: Quantity::BaseToughness,
                        }),
                        min: 3,
                    },
                )))),
                counter: CounterKind::Named("charge".into()),
                count: Amount::Fixed(1),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .card_in_hand(P0, spell)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    let card = s.find_in_hand_named(P0, "Test Base").unwrap();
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
    assert_eq!(s.player(P0).life, 22);
    let marked = |id| {
        s.object(id)
            .unwrap()
            .counters
            .contains_key(&CounterKind::Named("charge".into()))
    };
    assert!(marked(bears) && !marked(giant));
}

/// Rule 205.1a: "becomes a Vehicle artifact" loses the creature types for as
/// long as it lasts: becoming a creature again doesn't bring them back.
#[test]
fn a_permanent_that_loses_all_subtypes_stays_without_them_as_a_creature() {
    let becomes = |name: &str, changes: CharacteristicChanges| {
        instant(
            name,
            vec![TargetSpec::permanent()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(changes),
            ),
        )
    };
    let vehicle = becomes(
        "Test Vehicle",
        CharacteristicChanges {
            set_types: Some(vec![CardType::Artifact]),
            lose_all_subtypes: true,
            set_subtypes: Some(vec!["Vehicle".into()]),
            ..Default::default()
        },
    );
    let creature = becomes(
        "Test Creature",
        CharacteristicChanges {
            add_types: vec![CardType::Creature],
            ..Default::default()
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, vehicle)
        .card_in_hand(P0, creature)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = ["Test Vehicle", "Test Creature"].iter().fold(s, |s, name| {
        let at = vec![Target::Object(bears)];
        resolve_top(&cast(&s, P0, &OracleId::new(*name), at, Payment::default()))
    });
    let c = s.characteristics(bears).unwrap();
    assert!(c.is_creature() && c.has_type(CardType::Artifact));
    assert_eq!(c.subtypes, vec!["Vehicle".to_string()]);
}

/// Rules 400.7 / 604.3: a card in a graveyard still has the ability that
/// defines its power and toughness, but no memory of what was chosen, paid
/// or exiled for the permanent it was, neither at once nor later.
#[test]
fn a_size_defined_by_a_choice_is_forgotten_as_the_permanent_leaves() {
    let count = |filter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::Count,
    };
    let of_chosen_player = ObjectFilter::permanent()
        .with_type(CardType::Land)
        .controlled_by(ControllerFilter::ChosenPlayer);
    let exiled_with_it = ObjectFilter::card_in_exile().exiled_with_source();
    let sizes = [
        ("Test Player", count(of_chosen_player), 2),
        ("Test Number", Amount::ChosenNumber, 5),
        ("Test Life", Amount::LifePaidAsEntered, 4),
        ("Test Exile", count(exiled_with_it), 1),
    ];
    for (name, size, there) in sizes {
        let creature = CardDefinition::creature(OracleId::new(name), name, "{1}", &[], 0, 0)
            .star_pt(true, true)
            .with_ability(Ability::Static(
                StaticAbility::CharacteristicPowerToughness {
                    power: size.clone(),
                    toughness: size,
                },
            ));
        let destroy = instant(
            "Test Destroy",
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        );
        let mut s = Scenario::new()
            .permanent(P0, creature)
            .battlefield(P1, &[FOREST, FOREST])
            .exile(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST])
            .library(P1, &[FOREST])
            .card_in_hand(P0, destroy)
            .build();
        let id = s.find_on_battlefield_named(P0, name).unwrap();
        let exiled = s.exile[0];
        let o = s.object_mut(id).unwrap();
        o.chosen_player = Some(P1);
        o.chosen_number = Some(5);
        o.life_paid_on_entry = Some(4);
        o.exiled_with = vec![exiled];
        assert_eq!(pt(&s, id), (Some(there), Some(there)), "{name}");
        let at = vec![Target::Object(id)];
        let spell = OracleId::new("Test Destroy");
        let s = resolve_top(&cast(&s, P0, &spell, at, Payment::default()));
        let card = |s: &GameState| {
            let mut cards = s.player(P0).graveyard.iter().copied();
            let card = cards.find(|c| s.object(*c).unwrap().name() == name);
            let c = s.characteristics(card.unwrap()).unwrap();
            (c.power, c.toughness)
        };
        assert_eq!(card(&s), (Some(0), Some(0)), "{name}, just destroyed");
        let s = advance_until(&s, |s| s.turn.number == 2);
        assert_eq!(card(&s), (Some(0), Some(0)), "{name}, a turn later");
    }
}
