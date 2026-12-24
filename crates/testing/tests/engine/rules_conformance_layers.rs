//! Rules conformance: continuous effects and the layer system, written from
//! the Comprehensive Rules (604 static abilities, 611 continuous effects,
//! 613 interaction of continuous effects, 707 copiable values as layer 1),
//! mostly the rules' own worked examples. `rules_layers.rs` holds the
//! earlier, card-driven layer tests; nothing here repeats them.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn oracle(name: &str) -> OracleId {
    OracleId::new(format!("test-{name}"))
}

/// A vanilla creature.
fn creature(name: &str, cost: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(oracle(name), name, cost, &["Ogre"], power, toughness)
}

/// An enchantment with these static abilities.
fn enchantment(name: &str, statics: Vec<StaticAbility>) -> CardDefinition {
    statics.into_iter().fold(
        CardDefinition::enchantment(oracle(name), name, "{0}"),
        |c, a| c.with_ability(Ability::Static(a)),
    )
}

/// An Aura (enchant creature) with these static abilities.
fn aura(name: &str, statics: Vec<StaticAbility>) -> CardDefinition {
    statics.into_iter().fold(
        CardDefinition::aura(oracle(name), name, "{0}", ObjectFilter::creature()),
        |c, a| c.with_ability(Ability::Static(a)),
    )
}

/// A {0} instant.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(oracle(name), name, "{0}").spell(targets, effect)
}

/// "Target creature [changes] until end of turn."
fn target_becomes(name: &str, changes: CharacteristicChanges) -> CardDefinition {
    instant(
        name,
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(changes),
        ),
    )
}

/// "Target creature becomes [color] until end of turn."
fn turns_color(name: &str, color: Color) -> CardDefinition {
    target_becomes(
        name,
        CharacteristicChanges {
            set_colors: Some(vec![color]),
            ..Default::default()
        },
    )
}

/// "[Filter] [changes]" as a static ability.
fn set(filter: ObjectFilter, changes: CharacteristicChanges) -> StaticAbility {
    StaticAbility::SetCharacteristics { filter, changes }
}

/// Casts the card named `name` from `player`'s hand and resolves it.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s
        .find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"));
    resolve_top(&cast_from(s, player, card, targets, Payment::from_pool()).unwrap())
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

// ----- Layer 7 and the order of layers (613.1, 613.4, 613.5) -------------------------------

/// Rules 613.1g / 613.4 / 613.4b / 613.4c / 613.5 (its second example, Gray Ogre) / 208.4 / 208.4a:
/// a +1/+1 counter (7c) makes it 3/3, "+4/+4 until end of turn" (7c) 7/7,
/// "creatures you control get +0/+2" (7c) 7/9, and "becomes 0/1 until end
/// of turn" (7b) sets the base it all applies to: 5/8.
#[test]
fn gray_ogre_through_the_power_and_toughness_sublayers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE])
        .counters(P0, &GRAY_OGRE, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(
            P0,
            instant(
                "Plus Four",
                vec![TargetSpec::creature()],
                Effect::pump(0, 4, 4),
            ),
        )
        .card_in_hand(
            P0,
            CardDefinition::enchantment(oracle("Walls"), "Walls", "{0}").with_ability(
                Ability::anthem(ObjectFilter::creature().you_control(), 0, 2),
            ),
        )
        .card_in_hand(
            P0,
            target_becomes(
                "Zero One",
                CharacteristicChanges {
                    set_base_pt: Some((0, 1)),
                    ..Default::default()
                },
            ),
        )
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)));
    let s = cast_named(&s, P0, "Plus Four", vec![Target::Object(ogre)]);
    assert_eq!(pt(&s, ogre), (Some(7), Some(7)));
    let s = cast_named(&s, P0, "Walls", vec![]);
    assert_eq!(pt(&s, ogre), (Some(7), Some(9)));
    let s = cast_named(&s, P0, "Zero One", vec![Target::Object(ogre)]);
    assert_eq!(pt(&s, ogre), (Some(5), Some(8)));
}

/// Rules 611.1 / 611.3 / 613.1e / 613.5 (its first example) / 611.3a-b: Honor of the Pure
/// ("white creatures you control get +1/+1", 7c) applies to whatever is
/// white after layer 5 at each moment: a black 2/2 turned white is 3/3,
/// turned red again 2/2; and only while Honor is on the battlefield.
#[test]
fn honor_of_the_pure_follows_color_changes() {
    let s = Scenario::new()
        .battlefield(P0, &[HONOR_OF_THE_PURE])
        .permanent(
            P0,
            CardDefinition::creature(
                oracle("Black Ogre"),
                "Black Ogre",
                "{1}{B}",
                &["Ogre"],
                2,
                2,
            ),
        )
        .card_in_hand(P0, turns_color("Whiten", Color::White))
        .card_in_hand(P0, turns_color("Redden", Color::Red))
        .card_in_hand(P0, turns_color("Whiten Again", Color::White))
        .card_in_hand(
            P0,
            instant(
                "Disenchant Honor",
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let ogre = named(&s, P0, "Black Ogre");
    let honor = s.find_on_battlefield(P0, &HONOR_OF_THE_PURE).unwrap();
    assert_eq!(pt(&s, ogre), (Some(2), Some(2)));
    let s = cast_named(&s, P0, "Whiten", vec![Target::Object(ogre)]);
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)), "white: Honor applies");
    let s = cast_named(&s, P0, "Redden", vec![Target::Object(ogre)]);
    assert_eq!(pt(&s, ogre), (Some(2), Some(2)), "red: it stops applying");
    let s = cast_named(&s, P0, "Whiten Again", vec![Target::Object(ogre)]);
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)));
    // 611.3b: only while the permanent generating it is on the battlefield.
    let s = cast_named(&s, P0, "Disenchant Honor", vec![Target::Object(honor)]);
    assert_eq!(pt(&s, ogre), (Some(2), Some(2)));
}

/// Rules 613.1c / 613.1e / 613.4c: a text change (layer 3) applies before
/// colors are settled (layer 5) and before the bonus (7c): Mind Bend turns
/// Crusade's "white creatures" into "black creatures", and a red creature
/// made black until end of turn gets the bonus; a white one doesn't.
#[test]
fn a_text_change_comes_before_the_color_and_power_layers() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUSADE, GRAY_OGRE, SAVANNAH_LIONS])
        .hand(P0, &[MIND_BEND])
        .mana(P0, ManaType::Blue, 1)
        .card_in_hand(P0, turns_color("Blacken", Color::Black))
        .build();
    let crusade = s.find_on_battlefield(P0, &CRUSADE).unwrap();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(pt(&s, lions), (Some(3), Some(2)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_BEND,
        vec![Target::Object(crusade)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change choice, got {:?}", s.pending);
    };
    let white_to_black = (
        mtg_engine::effect::TextWord::Color(Color::White),
        mtg_engine::effect::TextWord::Color(Color::Black),
    );
    let i = options.iter().position(|o| *o == white_to_black).unwrap();
    let s = option(&s, P0, i);
    assert_eq!(pt(&s, lions), (Some(2), Some(1)), "white: no longer");
    assert_eq!(pt(&s, ogre), (Some(2), Some(2)));
    let s = cast_named(&s, P0, "Blacken", vec![Target::Object(ogre)]);
    assert_eq!(
        pt(&s, ogre),
        (Some(3), Some(3)),
        "black: Crusade as changed"
    );
}

/// Rule 613.9 (its second example): "white creatures get +1/+1" and
/// "enchanted creature is white": the enchanted creature gets the bonus
/// whichever came first, since color (layer 5) applies before 7c.
#[test]
fn a_color_set_by_an_aura_counts_for_an_earlier_anthem() {
    for aura_first in [true, false] {
        let honor = || {
            CardDefinition::enchantment(oracle("White Anthem"), "White Anthem", "{0}").with_ability(
                Ability::anthem(ObjectFilter::creature().color(Color::White), 1, 1),
            )
        };
        let paint = aura(
            "Whitewash",
            vec![set(
                ObjectFilter::attached(),
                CharacteristicChanges {
                    set_colors: Some(vec![Color::White]),
                    ..Default::default()
                },
            )],
        );
        let mut sc = Scenario::new().permanent(P0, creature("Ogre", "{1}{R}", 2, 2));
        if aura_first {
            sc = sc.card_in_hand(P0, paint).permanent(P0, honor());
        } else {
            sc = sc.permanent(P0, honor()).card_in_hand(P0, paint);
        }
        let s = sc.build();
        let ogre = named(&s, P0, "Ogre");
        let s = cast_named(&s, P0, "Whitewash", vec![Target::Object(ogre)]);
        assert_eq!(pt(&s, ogre), (Some(3), Some(3)), "aura first: {aura_first}");
    }
}

/// A 1/3 creature with "{0}: sacrifice" +0/+1 equipment-like enchantment.
fn one_three_with_plus_zero_one() -> GameState {
    Scenario::new()
        .permanent(P0, creature("One Three", "{1}", 1, 3))
        .permanent(
            P0,
            CardDefinition::enchantment(oracle("Plus Zero One"), "Plus Zero One", "{0}")
                .with_ability(Ability::anthem(
                    ObjectFilter::creature().you_control(),
                    0,
                    1,
                ))
                .with_ability(Ability::activated(
                    vec![Cost::SacrificeThis],
                    vec![],
                    Effect::Sequence(vec![]),
                )),
        )
        .card_in_hand(P0, switcher("Switch"))
        .card_in_hand(P0, switcher("Switch Again"))
        .build()
}

fn switcher(name: &str) -> CardDefinition {
    instant(
        name,
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::SwitchPowerToughness,
        ),
    )
}

/// Rule 613.4d (its second example): a 1/3 with +0/+1, switched, is 4/1;
/// if the +0/+1 ends before the switch does, it's 3/1.
#[test]
fn a_switched_creature_whose_bonus_ends() {
    let s = one_three_with_plus_zero_one();
    let c = named(&s, P0, "One Three");
    let s = cast_named(&s, P0, "Switch", vec![Target::Object(c)]);
    assert_eq!(pt(&s, c), (Some(4), Some(1)));
    let bonus = named(&s, P0, "Plus Zero One");
    let s = resolve_top(&activate(&s, P0, bonus, 1, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, c), (Some(3), Some(1)));
}

/// Rule 613.4d (its third example): two switches cancel: 1/4.
#[test]
fn two_switches_cancel() {
    let s = one_three_with_plus_zero_one();
    let c = named(&s, P0, "One Three");
    let s = cast_named(&s, P0, "Switch", vec![Target::Object(c)]);
    let s = cast_named(&s, P0, "Switch Again", vec![Target::Object(c)]);
    assert_eq!(pt(&s, c), (Some(1), Some(4)));
}

/// Rules 613.3 / 613.4a / 604.3: a characteristic-defining ability (7a)
/// applies before an effect that sets power and toughness (7b), even one
/// with an earlier timestamp: Tarmogoyf under an older "creatures have base
/// power and toughness 1/1" is 1/1; a +1/+1 counter still applies after
/// (7c).
#[test]
fn a_characteristic_defining_ability_applies_before_an_older_setting_effect() {
    let s = Scenario::new()
        .permanent(
            P0,
            enchantment(
                "Small World",
                vec![set(
                    ObjectFilter::creature(),
                    CharacteristicChanges {
                        set_base_pt: Some((1, 1)),
                        ..Default::default()
                    },
                )],
            ),
        )
        .battlefield(P0, &[TARMOGOYF])
        .graveyard(P1, &[GRAY_OGRE, FOREST, LIGHTNING_BOLT])
        .build();
    let goyf = s.find_on_battlefield(P0, &TARMOGOYF).unwrap();
    assert_eq!(pt(&s, goyf), (Some(1), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[TARMOGOYF])
        .graveyard(P1, &[GRAY_OGRE, FOREST, LIGHTNING_BOLT])
        .counters(P0, &TARMOGOYF, CounterKind::PlusOnePlusOne, 1)
        .build();
    let goyf = s.find_on_battlefield(P0, &TARMOGOYF).unwrap();
    assert_eq!(pt(&s, goyf), (Some(4), Some(5)), "3 types: 3/4, +1/+1");
}

// ----- 613.6: an effect keeps applying in later layers ----------------------------------

/// "Each other non-Aura enchantment is a creature in addition to its other
/// types and has base power and base toughness each equal to its mana
/// value" (Opalescence).
fn opalescence() -> CardDefinition {
    let mv = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::enchantment(oracle("Opalescence"), "Opalescence", "{2}{W}{W}").with_ability(
        Ability::Static(set(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .not_subtype("Aura")
                .other(),
            CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt_amounts: Some((mv(), mv())),
                ..Default::default()
            },
        )),
    )
}

/// "All creatures lose all abilities and have base power and toughness
/// 1/1" (Humility).
fn humility() -> CardDefinition {
    CardDefinition::enchantment(oracle("Humility"), "Humility", "{2}{W}{W}").with_ability(
        Ability::Static(set(
            ObjectFilter::creature(),
            CharacteristicChanges {
                lose_all_abilities: true,
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        )),
    )
}

/// Rule 613.6 (Humility and Opalescence, their rulings): Opalescence makes
/// Humility a 4/4 creature in layer 4; in layer 6 Humility's effect makes
/// every creature, Humility included, lose all abilities, yet having
/// started it keeps applying in 7b. With Opalescence later, its 7b effect
/// comes last and Humility is 4/4; with Humility later, every creature,
/// Humility too, is 1/1. Opalescence itself isn't a creature.
#[test]
fn humility_and_opalescence() {
    for opalescence_last in [true, false] {
        let mut sc = Scenario::new().battlefield(P0, &[GRAY_OGRE]);
        sc = if opalescence_last {
            sc.permanent(P0, humility()).permanent(P0, opalescence())
        } else {
            sc.permanent(P0, opalescence()).permanent(P0, humility())
        };
        let s = sc.build();
        let hum = named(&s, P0, "Humility");
        let opal = named(&s, P0, "Opalescence");
        let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
        let expected = if opalescence_last { 4 } else { 1 };
        assert!(s.is_creature(hum));
        assert!(!s.is_creature(opal));
        assert_eq!(
            pt(&s, hum),
            (Some(expected), Some(expected)),
            "Opalescence last: {opalescence_last}"
        );
        assert!(s.abilities_of(hum).is_empty(), "Humility lost its ability");
        assert_eq!(
            pt(&s, ogre),
            (Some(1), Some(1)),
            "Opalescence last: {opalescence_last}"
        );
    }
}

/// Rules 613.6 / 305.7: a nonbasic land with "nonbasic lands are
/// Mountains" loses that ability by its own effect in layer 4, but the
/// effect applied to every nonbasic land at once: the other one is a
/// Mountain too.
#[test]
fn a_type_changing_ability_that_removes_itself_still_applies_to_others() {
    let moon_land =
        CardDefinition::land(oracle("Moon Land"), "Moon Land").with_ability(Ability::Static(set(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
            CharacteristicChanges {
                set_subtypes: Some(vec!["Mountain".into()]),
                ..Default::default()
            },
        )));
    let s = Scenario::new()
        .permanent(P0, moon_land)
        .battlefield(P1, &[MUTAVAULT])
        .build();
    let moon = named(&s, P0, "Moon Land");
    let vault = s.find_on_battlefield(P1, &MUTAVAULT).unwrap();
    for land in [moon, vault] {
        assert_eq!(
            s.characteristics(land).unwrap().subtypes,
            vec!["Mountain".to_string()]
        );
        assert_eq!(
            s.abilities_of(land),
            vec![Ability::tap_for_mana(ManaType::Red)]
        );
    }
}

/// Rule 613.6 (its third example): "all noncreature artifacts become 2/2
/// artifact creatures until end of turn" applies in 7b to the same
/// permanents it changed in layer 4, though they're no longer noncreature
/// artifacts by then.
#[test]
fn a_type_change_and_its_power_setting_apply_to_the_same_objects() {
    let animate = CardDefinition::sorcery(oracle("Animate All"), "Animate All", "{0}").spell(
        vec![],
        Effect::until_end_of_turn(
            Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_type(CardType::Creature),
            ),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((2, 2)),
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_INGOT, JUGGERNAUT])
        .card_in_hand(P0, animate)
        .build();
    let ingot = s.find_on_battlefield(P0, &DARKSTEEL_INGOT).unwrap();
    let juggernaut = s.find_on_battlefield(P0, &JUGGERNAUT).unwrap();
    let s = cast_named(&s, P0, "Animate All", vec![]);
    assert!(s.is_creature(ingot));
    assert_eq!(pt(&s, ingot), (Some(2), Some(2)));
    assert_eq!(pt(&s, juggernaut), (Some(5), Some(3)), "already a creature");
}

/// Rule 613.6 (its second example, Act of Treason; here Threaten): the
/// control change applies in layer 2 and the haste in layer 6.
#[test]
fn a_control_change_and_haste_from_one_spell() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRAY_OGRE])
        .hand(P0, &[THREATEN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let ogre = s.find_on_battlefield(P1, &GRAY_OGRE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THREATEN,
        vec![Target::Object(ogre)],
        Payment::from_pool(),
    ));
    let o = s.object(ogre).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(ogre, Keyword::Haste));
}

// ----- Timestamps (613.7) --------------------------------------------------------------

/// "[Creatures] have flying" / "lose flying" as static abilities.
fn flying(name: &str, gain: bool) -> CardDefinition {
    let changes = if gain {
        StaticAbility::GrantAbility {
            filter: ObjectFilter::creature(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        }
    } else {
        set(
            ObjectFilter::creature(),
            CharacteristicChanges {
                lose_keywords: vec![Keyword::Flying],
                ..Default::default()
            },
        )
    };
    enchantment(name, vec![changes])
}

/// Rules 613.7 / 613.7d / 613.9 (its first example, from static abilities):
/// "creatures have flying" and "creatures lose flying" don't depend on each
/// other, so the one whose source entered the battlefield later wins.
#[test]
fn the_later_object_wins_between_gaining_and_losing_an_ability() {
    for gain_last in [true, false] {
        let (first, last) = if gain_last {
            (flying("Grounding", false), flying("Wings", true))
        } else {
            (flying("Wings", true), flying("Grounding", false))
        };
        let last_name = last.name.clone();
        let s = Scenario::new()
            .battlefield(P0, &[GRAY_OGRE])
            .permanent(P0, first)
            .card_in_hand(P0, last)
            .build();
        let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
        // Cast now, it enters (613.7d) after the other.
        let s = cast_named(&s, P0, &last_name, vec![]);
        assert_eq!(s.has_keyword(ogre, Keyword::Flying), gain_last);
    }
}

/// Rules 613.7b / 613.9: effects of resolved spells get their timestamps as
/// they're created: "loses flying until end of turn" then "gains flying
/// until end of turn" leaves it flying, the other order doesn't.
#[test]
fn resolved_effects_apply_in_the_order_they_were_created() {
    for gain_last in [true, false] {
        let lose = target_becomes(
            "Clip Wings",
            CharacteristicChanges {
                lose_keywords: vec![Keyword::Flying],
                ..Default::default()
            },
        );
        let gain = instant(
            "Give Wings",
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        );
        let s = Scenario::new()
            .battlefield(P0, &[SERRA_ANGEL])
            .card_in_hand(P0, lose)
            .card_in_hand(P0, gain)
            .build();
        let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
        let t = vec![Target::Object(angel)];
        let order = if gain_last {
            ["Clip Wings", "Give Wings"]
        } else {
            ["Give Wings", "Clip Wings"]
        };
        let s = cast_named(&s, P0, order[0], t.clone());
        let s = cast_named(&s, P0, order[1], t);
        assert_eq!(s.has_keyword(angel, Keyword::Flying), gain_last);
    }
}

/// Rules 613.1f / 613.7c / 122.1b: a flying counter is an ability-adding
/// effect in layer 6 with the timestamp it got as it was put on: placed
/// after "creatures lose flying" entered, the creature flies; a second
/// "creatures lose flying" entering after it wins again.
#[test]
fn a_keyword_counter_has_the_timestamp_of_when_it_was_put_on() {
    let wing = instant(
        "Wing Counter",
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::Named("flying".into()),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE])
        .permanent(P0, flying("Grounding", false))
        .card_in_hand(P0, wing)
        .card_in_hand(P0, flying("Grounding Again", false))
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let s = cast_named(&s, P0, "Wing Counter", vec![Target::Object(ogre)]);
    assert!(s.has_keyword(ogre, Keyword::Flying), "the counter is later");
    let s = cast_named(&s, P0, "Grounding Again", vec![]);
    assert!(!s.has_keyword(ogre, Keyword::Flying));
}

/// Rule 613.7a (its example): Rune of Flight on Colossus Hammer grants the
/// Hammer "equipped creature has flying" with the Rune's timestamp, later
/// than the Hammer's "equipped creature loses flying"; when the Hammer is
/// attached to another creature both get new timestamps in the same
/// relative order, so the equipped creature still flies.
#[test]
fn a_granted_static_keeps_its_order_when_its_object_gets_a_new_timestamp() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, GRAY_OGRE])
        .attached(P0, &COLOSSUS_HAMMER, P0, &SERRA_ANGEL)
        .attached(P0, &RUNE_OF_FLIGHT, P0, &COLOSSUS_HAMMER)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let hammer = s.find_on_battlefield(P0, &COLOSSUS_HAMMER).unwrap();
    assert_eq!(pt(&s, angel), (Some(14), Some(14)));
    assert!(s.has_keyword(angel, Keyword::Flying));
    let equip = s
        .abilities_of(hammer)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hammer,
            equip,
            vec![Target::Object(ogre)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, ogre), (Some(12), Some(12)));
    assert!(
        s.has_keyword(ogre, Keyword::Flying),
        "the Rune's grant is still later"
    );
    assert_eq!(pt(&s, angel), (Some(4), Some(4)));
    assert!(
        s.has_keyword(angel, Keyword::Flying),
        "its own flying again"
    );
}

/// Rules 613.7e / 613.9 (Shadowspear's ruling): "permanents your opponents
/// control lose hexproof until end of turn" doesn't stop an Equipment
/// attached after it resolved from granting hexproof: the Equipment's
/// effect is later.
#[test]
fn hexproof_granted_after_a_lose_hexproof_effect_resolved_applies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHADOWSPEAR])
        .battlefield(P1, &[GRAY_OGRE, SWIFTFOOT_BOOTS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let spear = s.find_on_battlefield(P0, &SHADOWSPEAR).unwrap();
    let ogre = s.find_on_battlefield(P1, &GRAY_OGRE).unwrap();
    let boots = s.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, spear, "lose hexproof");
    let s = resolve_top(&activate(&s, P0, spear, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.priority, Some(P1));
    let equip = s
        .abilities_of(boots)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P1,
            boots,
            equip,
            vec![Target::Object(ogre)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(ogre, Keyword::Hexproof));
    assert!(s.has_keyword(ogre, Keyword::Haste));
}

// ----- Dependency (613.8) ------------------------------------------------------------------

/// Rules 613.8 / 613.8a-b: a creature's "other creatures you control have flying"
/// depends on an Aura's "enchanted creature loses all abilities" (applying
/// the Aura removes the ability that generates it), so it waits for the
/// Aura and never applies, though its timestamp is earlier.
#[test]
fn a_granting_ability_removed_by_a_later_effect_grants_nothing() {
    let lord = CardDefinition::creature(oracle("Sky Lord"), "Sky Lord", "{3}", &["Bird"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control().other(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        }));
    let s = Scenario::new()
        .permanent(P0, lord)
        .battlefield(P0, &[GRAY_OGRE])
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    assert!(s.has_keyword(ogre, Keyword::Flying));
    let s = Scenario::new()
        .permanent(P0, {
            CardDefinition::creature(oracle("Sky Lord"), "Sky Lord", "{3}", &["Bird"], 2, 2)
                .with_ability(Ability::Static(StaticAbility::GrantAbility {
                    filter: ObjectFilter::creature().you_control().other(),
                    ability: Box::new(Ability::Keyword(Keyword::Flying)),
                }))
        })
        .battlefield(P0, &[GRAY_OGRE])
        .build();
    let lord = named(&s, P0, "Sky Lord");
    let s = Scenario::new()
        .attached(P1, &EATEN_BY_PIRANHAS, P0, &oracle("Sky Lord"))
        .add_to(&s);
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    assert!(s.abilities_of(lord).is_empty());
    assert!(!s.has_keyword(ogre, Keyword::Flying));
}

/// Rules 613.8a-b: "creatures with flying have first strike" depends on a
/// later "creatures have flying" (applying it changes what the first
/// applies to), so it waits for it: a creature without printed flying gets
/// both, whichever entered first.
#[test]
fn an_ability_grant_waits_for_the_grant_that_changes_what_it_applies_to() {
    for flying_first in [true, false] {
        let first_strike = enchantment(
            "Sky Duelists",
            vec![StaticAbility::GrantAbility {
                filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            }],
        );
        let mut sc = Scenario::new().battlefield(P0, &[GRAY_OGRE]);
        sc = if flying_first {
            sc.permanent(P0, flying("Wings", true))
                .permanent(P0, first_strike)
        } else {
            sc.permanent(P0, first_strike)
                .permanent(P0, flying("Wings", true))
        };
        let s = sc.build();
        let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
        assert!(s.has_keyword(ogre, Keyword::Flying));
        assert!(
            s.has_keyword(ogre, Keyword::FirstStrike),
            "flying first: {flying_first}"
        );
    }
}

/// Rules 613.1b / 613.1g: control is settled in layer 2, before "creatures
/// you control get +1/+1" (7c) looks at who controls what: a creature
/// taken with Threaten gets the taker's anthem, not its owner's.
#[test]
fn control_is_settled_before_later_layers_read_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .battlefield(P1, &[GRAY_OGRE, GLORIOUS_ANTHEM, GLORIOUS_ANTHEM])
        .hand(P0, &[THREATEN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let ogre = s.find_on_battlefield(P1, &GRAY_OGRE).unwrap();
    assert_eq!(pt(&s, ogre), (Some(4), Some(4)), "its owner's two anthems");
    let s = resolve_top(&cast(
        &s,
        P0,
        &THREATEN,
        vec![Target::Object(ogre)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)), "P0's anthem only");
}

/// Rules 604.1 / 604.2: a static ability's effect lasts only while its permanent
/// has the ability: a lord turned into a vanilla Frog until end of turn
/// stops giving +1/+1, and gives it again after the turn.
#[test]
fn a_static_ability_applies_only_while_its_permanent_has_it() {
    let lord = CardDefinition::creature(oracle("Ogre Lord"), "Ogre Lord", "{3}", &["Ogre"], 2, 2)
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control().other(),
            1,
            1,
        ));
    let s = Scenario::new()
        .permanent(P0, lord)
        .battlefield(P0, &[GRAY_OGRE])
        .hand(P0, &[TURN_TO_FROG])
        .mana(P0, ManaType::Blue, 2)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let lord = named(&s, P0, "Ogre Lord");
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURN_TO_FROG,
        vec![Target::Object(lord)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, ogre), (Some(2), Some(2)));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)));
}

/// Rule 604.4: an Equipment's static ability doesn't target: moved to
/// another creature, it stops modifying the first and modifies the new one.
#[test]
fn an_equipment_moved_modifies_its_new_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE, SAVANNAH_LIONS])
        .attached(P0, &SWIFTFOOT_BOOTS, P0, &GRAY_OGRE)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let boots = s.find_on_battlefield(P0, &SWIFTFOOT_BOOTS).unwrap();
    assert!(s.has_keyword(ogre, Keyword::Hexproof));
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
    assert!(!s.has_keyword(ogre, Keyword::Hexproof));
    assert!(s.has_keyword(lions, Keyword::Hexproof));
}

// ----- Continuous effects from resolving spells (611.2) ----------------------------------

/// Rule 611.2c (its first example): "all white creatures get +1/+1 until
/// end of turn" affects the white creatures as it resolves, even after one
/// changes color, and not a creature that turns white or enters afterwards.
#[test]
fn a_resolved_effect_locks_in_the_objects_it_affects() {
    let rally = CardDefinition::instant(oracle("White Rally"), "White Rally", "{0}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().color(Color::White)),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, GRAY_OGRE])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .card_in_hand(P0, rally)
        .card_in_hand(P0, turns_color("Whiten", Color::White))
        .card_in_hand(P0, turns_color("Redden", Color::Red))
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let s = cast_named(&s, P0, "White Rally", vec![]);
    assert_eq!(pt(&s, lions), (Some(3), Some(2)));
    assert_eq!(pt(&s, ogre), (Some(2), Some(2)));
    let s = cast_named(&s, P0, "Redden", vec![Target::Object(lions)]);
    assert_eq!(pt(&s, lions), (Some(3), Some(2)), "still affected");
    let s = cast_named(&s, P0, "Whiten", vec![Target::Object(ogre)]);
    assert_eq!(pt(&s, ogre), (Some(2), Some(2)), "turned white afterwards");
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let new_lions = *s.battlefield.last().unwrap();
    assert_ne!(new_lions, lions);
    assert_eq!(pt(&s, new_lions), (Some(2), Some(1)), "entered afterwards");
}

/// Rules 611.2b (its example, Master Thief): "gain control of target
/// artifact for as long as you control this creature": if Master Thief has
/// left before the ability resolves, the duration is over before the
/// effect began, so it does nothing; otherwise it takes the artifact.
#[test]
fn a_for_as_long_as_duration_that_ended_before_it_began_does_nothing() {
    for bounce in [false, true] {
        let s = Scenario::new()
            .battlefield(P1, &[DARKSTEEL_INGOT])
            .hand(P0, &[MASTER_THIEF, UNSUMMON])
            .mana(P0, ManaType::Blue, 5)
            .build();
        let ingot = s.find_on_battlefield(P1, &DARKSTEEL_INGOT).unwrap();
        let s = resolve_top(&cast(&s, P0, &MASTER_THIEF, vec![], Payment::from_pool()));
        let s = choose_targets(&s, P0, vec![Target::Object(ingot)]);
        let s = if bounce {
            let thief = s.find_on_battlefield(P0, &MASTER_THIEF).unwrap();
            resolve_top(&cast(
                &s,
                P0,
                &UNSUMMON,
                vec![Target::Object(thief)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = resolve_top(&s);
        assert!(s.stack.is_empty());
        let expected = if bounce { P1 } else { P0 };
        assert_eq!(
            s.object(ingot).unwrap().controller,
            expected,
            "bounced: {bounce}"
        );
    }
}

/// Rule 611.2e (its example's kind, Rise from the Grave): "put [it] onto the
/// battlefield ... that creature is a black Zombie in addition" applies as
/// it enters, so "whenever a Zombie enters" triggers.
#[test]
fn an_is_effect_of_the_spell_putting_a_permanent_onto_the_battlefield_applies_as_it_enters() {
    let watcher = CardDefinition::enchantment(oracle("Zombie Watch"), "Zombie Watch", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().subtype("Zombie")),
                vec![],
                Effect::gain_life(3),
            )
            .with_text("Whenever a Zombie enters, you gain 3 life."),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .graveyard(P1, &[GRAY_OGRE])
        .hand(P0, &[RISE_FROM_THE_GRAVE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let ogre = s.find_in_graveyard(P1, &GRAY_OGRE).unwrap();
    let life = s.player(P0).life;
    let s = resolve_top(&cast(
        &s,
        P0,
        &RISE_FROM_THE_GRAVE,
        vec![Target::Object(ogre)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the Zombie trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 3);
}

/// Rules 611.2d / 608.2h: "target creature gets +X/+X until end of turn,
/// where X is the number of creatures you control" fixes X as it resolves.
#[test]
fn a_variable_in_a_resolved_effect_is_fixed_on_resolution() {
    let count = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::Count,
    };
    let rally = instant(
        "Count Up",
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: count(),
            toughness: count(),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE, SAVANNAH_LIONS])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .card_in_hand(P0, rally)
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let s = cast_named(&s, P0, "Count Up", vec![Target::Object(ogre)]);
    assert_eq!(pt(&s, ogre), (Some(4), Some(4)));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, ogre), (Some(4), Some(4)), "X stays 2");
}

/// Rule 611.2a: an effect of a resolved spell with no stated duration lasts
/// until the end of the game, past the cleanup step.
#[test]
fn an_effect_with_no_duration_lasts_indefinitely() {
    let grow = instant(
        "Grow For Good",
        vec![TargetSpec::creature()],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::ModifyPowerToughness {
                power: 2,
                toughness: 2,
            },
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE])
        .card_in_hand(P0, grow)
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let s = cast_named(&s, P0, "Grow For Good", vec![Target::Object(ogre)]);
    assert_eq!(pt(&s, ogre), (Some(4), Some(4)));
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(pt(&s, ogre), (Some(4), Some(4)));
}

// ----- Rules-modifying effects after the layers (613.11) ------------------------------

/// Rule 613.11: an effect that modifies the rules ("creatures with power 3
/// or greater can't attack or block") applies after every characteristic
/// is known: a 2/2 made 3/3 by an anthem can't attack.
#[test]
fn a_rules_effect_reads_characteristics_after_every_layer() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P1,
            enchantment(
                "Low Ceiling",
                vec![StaticAbility::Restriction {
                    filter: ObjectFilter::creature().min_power(3),
                    restriction: Restriction::CantAttackOrBlock,
                }],
            ),
        )
        .battlefield(P0, &[GRAY_OGRE, GLORIOUS_ANTHEM])
        .permanent(P0, creature("Small Ogre", "{1}", 1, 1))
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let small = named(&s, P0, "Small Ogre");
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)));
    let try_attack = |a: ObjectId| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: a,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_attack(ogre).is_err(), "3/3 after the anthem");
    assert!(try_attack(small).is_ok(), "2/2 after the anthem");
}

// ----- Copiable values: layer 1 (707, 613.2) ------------------------------------------

/// Rules 707.1 / 707.2 (its first example, Chimeric Staff) / 613.1a / 613.2c: a Clone
/// copying a Staff that an effect made a 5/5 Construct artifact creature
/// copies only the printed values: it's a noncreature artifact named
/// Chimeric Staff, with the Staff's ability.
#[test]
fn a_copy_takes_only_copiable_values() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIMERIC_STAFF])
        .hand(P0, &[CLONE])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let staff = s.find_on_battlefield(P0, &CHIMERIC_STAFF).unwrap();
    let s = resolve_top(&activate_x(&s, P0, staff, 0, vec![], Payment::from_pool(), 5).unwrap());
    assert_eq!(pt(&s, staff), (Some(5), Some(5)));
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![staff]);
    let copy = *s.battlefield.last().unwrap();
    assert_ne!(copy, staff);
    let c = s.characteristics(copy).unwrap();
    assert_eq!(c.name, "Chimeric Staff");
    assert_eq!(c.types, vec![CardType::Artifact]);
    assert!(c.subtypes.is_empty());
    assert!(
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_))),
        "the Staff's ability"
    );
}

/// Rules 707.3 (its first example) / 707.9a / 707.9c / 707.2b / 707.4:
/// Vesuvan Doppelganger copies Runeclaw Bear except its color and with its
/// upkeep ability; a Clone copying the Doppelganger copies those copiable
/// values: a blue 2/2 Bear named Runeclaw Bear with the upkeep ability, and
/// not the +2/+2 effect on the Doppelganger. When the Doppelganger later
/// becomes a copy of Shivan Dragon, the Clone doesn't change, and the
/// Doppelganger keeps its +2/+2 (becoming a copy doesn't end other effects).
#[test]
fn a_copy_of_a_copy_uses_the_copiable_values_as_modified() {
    let grow = instant(
        "Grow For Good",
        vec![TargetSpec::creature()],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::ModifyPowerToughness {
                power: 2,
                toughness: 2,
            },
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[RUNECLAW_BEAR, SHIVAN_DRAGON])
        .hand(P0, &[VESUVAN_DOPPELGANGER])
        .card_in_hand(P0, grow)
        .hand(P1, &[CLONE])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &RUNECLAW_BEAR).unwrap();
    let dragon = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VESUVAN_DOPPELGANGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bear]);
    let dop = *s.battlefield.last().unwrap();
    let s = cast_named(&s, P0, "Grow For Good", vec![Target::Object(dop)]);
    assert_eq!(pt(&s, dop), (Some(4), Some(4)));
    // P1 casts the Clone on its turn, copying the Doppelganger.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let s = Scenario::new().mana(P1, ManaType::Blue, 4).add_to(&s);
    let s = resolve_top(&cast(&s, P1, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P1, vec![dop]);
    let clone = *s.battlefield.last().unwrap();
    let c = s.characteristics(clone).unwrap();
    assert_eq!(c.name, "Runeclaw Bear");
    assert_eq!(c.colors, vec![Color::Blue], "the Doppelganger's exception");
    assert_eq!(c.subtypes, vec!["Bear".to_string()]);
    assert_eq!(pt(&s, clone), (Some(2), Some(2)), "not the +2/+2");
    assert!(
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    );
    // P0's next upkeep: the Doppelganger becomes a copy of Shivan Dragon.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(dragon)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.characteristics(dop).unwrap().name, "Shivan Dragon");
    assert_eq!(pt(&s, dop), (Some(7), Some(7)), "5/5 and its +2/+2");
    let c = s.characteristics(clone).unwrap();
    assert_eq!(c.name, "Runeclaw Bear", "707.2b: the copy doesn't change");
    assert_eq!(pt(&s, clone), (Some(2), Some(2)));
}

/// Rules 707.2 / 707.2a: a copy's color comes from the copied mana cost;
/// a color-changing effect on the original (layer 5) isn't copied.
#[test]
fn a_copy_doesnt_copy_a_color_change() {
    let s = Scenario::new()
        .battlefield(P1, &[GRAY_OGRE])
        .hand(P0, &[CLONE])
        .mana(P0, ManaType::Blue, 4)
        .card_in_hand(P0, turns_color("Whiten", Color::White))
        .build();
    let ogre = s.find_on_battlefield(P1, &GRAY_OGRE).unwrap();
    let s = cast_named(&s, P0, "Whiten", vec![Target::Object(ogre)]);
    assert_eq!(s.characteristics(ogre).unwrap().colors, vec![Color::White]);
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![ogre]);
    let clone = *s.battlefield.last().unwrap();
    assert_eq!(s.characteristics(clone).unwrap().colors, vec![Color::Red]);
}

/// Rule 707.2c: a static ability's copy effect ("enchanted creature is a
/// copy of the chosen creature", Metamorphic Alteration) takes the copied
/// values when it first applies: the creature stays a copy after the
/// chosen creature has left the battlefield.
#[test]
fn a_static_copy_effect_fixes_its_values_when_it_begins() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[METAMORPHIC_ALTERATION, UNSUMMON])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &METAMORPHIC_ALTERATION,
        vec![Target::Object(ogre)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.characteristics(ogre).unwrap().name, "Serra Angel");
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.characteristics(ogre).unwrap().name, "Serra Angel");
    assert_eq!(pt(&s, ogre), (Some(4), Some(4)));
    assert!(s.has_keyword(ogre, Keyword::Flying));
}

/// A {G}-morph creature card cast face down from P0's hand with three of
/// P0's Forests; the face-down permanent.
fn cast_morph(s: &GameState, name: &str, forests: &[ObjectId]) -> (GameState, ObjectId) {
    let card = s.find_in_hand_named(P0, name).unwrap();
    let s = cast_from(
        s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::tap(forests)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    (s, id)
}

fn morph_creature(name: &str, cost: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(oracle(name), name, cost, &["Beast"], power, toughness)
        .with_ability(Ability::morph("{G}"))
}

/// "Target creature becomes a copy of another target creature."
fn becomes_copy() -> CardDefinition {
    instant(
        "Mimicry",
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::BecomeCopy {
            what: Objects::Target(0),
            of: Objects::Target(1),
            except: CopyExceptions::default(),
            keep_this_ability: false,
            until_end_of_turn: false,
        },
    )
}

/// Rules 707.3 (its third example, Grinning Demon and Branchsnap Lorian) / 613.2b: a
/// face-down permanent that becomes a copy of a face-up creature with
/// morph stays a nameless 2/2 (layer 1b after 1a, 613.2); it can be turned
/// face up for the copied morph cost and then has the copied values.
#[test]
fn a_face_down_permanent_that_becomes_a_copy_stays_face_down() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .card_in_hand(P0, morph_creature("Hidden Demon", "{2}{B}{B}", 6, 6))
        .permanent(P1, morph_creature("Lorian", "{1}{G}{G}", 4, 1))
        .card_in_hand(P0, becomes_copy())
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let lorian = named(&s, P1, "Lorian");
    let (s, demon) = cast_morph(&s, "Hidden Demon", &forests[..3]);
    let s = cast_named(
        &s,
        P0,
        "Mimicry",
        vec![Target::Object(demon), Target::Object(lorian)],
    );
    let c = s.characteristics(demon).unwrap();
    assert_eq!(pt(&s, demon), (Some(2), Some(2)));
    assert!(c.colors.is_empty() && c.subtypes.is_empty());
    assert!(s.object(demon).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, demon)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&forests[3..])
            })
            .build(),
    );
    assert_eq!(s.characteristics(demon).unwrap().name, "Lorian");
    assert_eq!(pt(&s, demon), (Some(4), Some(1)));
}

/// Rule 707.3 (its fourth example, Wandering Ones): a face-down permanent
/// that becomes a copy of a creature without morph can't be turned face up
/// as a special action (its copiable values have no morph cost).
#[test]
fn a_face_down_copy_of_a_creature_without_morph_cant_be_turned_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[RUNECLAW_BEAR])
        .card_in_hand(P0, morph_creature("Hidden Demon", "{2}{B}{B}", 6, 6))
        .card_in_hand(P0, becomes_copy())
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P1, &RUNECLAW_BEAR).unwrap();
    let (s, demon) = cast_morph(&s, "Hidden Demon", &forests[..3]);
    let s = cast_named(
        &s,
        P0,
        "Mimicry",
        vec![Target::Object(demon), Target::Object(bear)],
    );
    assert_eq!(pt(&s, demon), (Some(2), Some(2)));
    let turned = apply(
        &s,
        GameAction::turn_face_up(P0, demon)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&forests[3..])
            })
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(turned.is_err(), "no morph cost to pay");
}

/// Rules 707.5 (its second example, Wall of Omens; here Elvish Visionary):
/// a Clone that enters as a copy of a creature with "when this creature
/// enters, draw a card" has that ability as it enters, so it triggers.
#[test]
fn a_copy_entering_has_the_copied_enters_ability() {
    let s = Scenario::new()
        .battlefield(P1, &[ELVISH_VISIONARY])
        .hand(P0, &[CLONE])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST, FOREST])
        .build();
    let elf = s.find_on_battlefield(P1, &ELVISH_VISIONARY).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![elf]);
    assert_eq!(s.stack.len(), 1, "the copied enters trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
}

/// Rule 707.6 (its example): a Clone copying Adaptive Automaton doesn't
/// copy its creature type choice; the Clone's controller chooses anew.
#[test]
fn a_copy_makes_its_own_as_enters_choices() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE, RUNECLAW_BEAR])
        .hand(P0, &[ADAPTIVE_AUTOMATON, CLONE])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let bear = s.find_on_battlefield(P0, &RUNECLAW_BEAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADAPTIVE_AUTOMATON,
        vec![],
        Payment::from_pool(),
    ));
    let automaton = enter_choice_for(&s, &ADAPTIVE_AUTOMATON);
    let s = name(&s, P0, "Ogre");
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)));
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![automaton]);
    assert!(
        matches!(s.pending, Some(Decision::EnterChoice { .. })),
        "a new choice, got {:?}",
        s.pending
    );
    let s = name(&s, P0, "Bear");
    let clone = *s.battlefield.last().unwrap();
    let subtypes = s.characteristics(clone).unwrap().subtypes;
    assert!(subtypes.contains(&"Bear".to_string()));
    assert!(!subtypes.contains(&"Ogre".to_string()));
    assert_eq!(pt(&s, bear), (Some(3), Some(3)), "the copy's Bears");
    assert_eq!(pt(&s, ogre), (Some(3), Some(3)), "the original's Ogres");
}

/// Rules 707.9 / 707.9b (its example): Copy Artifact copying Juggernaut is an
/// enchantment in addition: an artifact creature enchantment, a 5/3
/// Juggernaut; a Clone copying it is an enchantment too.
#[test]
fn a_copy_exception_modifies_the_copiable_values() {
    let s = Scenario::new()
        .battlefield(P1, &[JUGGERNAUT])
        .hand(P0, &[COPY_ARTIFACT, CLONE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let juggernaut = s.find_on_battlefield(P1, &JUGGERNAUT).unwrap();
    let s = resolve_top(&cast(&s, P0, &COPY_ARTIFACT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![juggernaut]);
    let copy = *s.battlefield.last().unwrap();
    let mut types = s.characteristics(copy).unwrap().types;
    types.sort();
    let mut expected = vec![
        CardType::Artifact,
        CardType::Creature,
        CardType::Enchantment,
    ];
    expected.sort();
    assert_eq!(types, expected);
    assert_eq!(pt(&s, copy), (Some(5), Some(3)));
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![copy]);
    let clone = *s.battlefield.last().unwrap();
    assert!(
        s.characteristics(clone)
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
}

/// Rule 707.9f (its example): Moritte of the Frost copying a land that
/// became a creature until end of turn (Mutavault) would enter as a
/// noncreature permanent, so it gets neither the counters nor changeling;
/// it is legendary and snow.
#[test]
fn a_copy_exception_that_applies_only_to_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MUTAVAULT])
        .hand(P0, &[MORITTE_OF_THE_FROST])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Green, 1)
        .build();
    let vault = s.find_on_battlefield(P0, &MUTAVAULT).unwrap();
    let animate = ability_index(&s, vault, "becomes");
    let s = resolve_top(&activate(&s, P0, vault, animate, vec![], Payment::from_pool()).unwrap());
    assert!(s.is_creature(vault));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORITTE_OF_THE_FROST,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![vault]);
    let copy = *s.battlefield.last().unwrap();
    let c = s.characteristics(copy).unwrap();
    assert_eq!(c.name, "Mutavault");
    assert_eq!(c.types, vec![CardType::Land]);
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(c.supertypes.contains(&Supertype::Snow));
    assert!(s.object(copy).unwrap().counters.is_empty());
    assert!(!s.has_keyword(copy, Keyword::Changeling));
}

/// Rules 707.9a / 707.3: Phantasmal Image copying a Bear is a Bear
/// Illusion with "when this becomes the target ..., sacrifice it" as part
/// of its copiable values; a Clone copying the Image copies both.
#[test]
fn an_ability_gained_in_the_copying_is_copied_with_it() {
    let s = Scenario::new()
        .battlefield(P1, &[RUNECLAW_BEAR])
        .hand(P0, &[PHANTASMAL_IMAGE, CLONE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bear = s.find_on_battlefield(P1, &RUNECLAW_BEAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHANTASMAL_IMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bear]);
    let image = *s.battlefield.last().unwrap();
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![image]);
    let clone = *s.battlefield.last().unwrap();
    let c = s.characteristics(clone).unwrap();
    assert_eq!(c.name, "Runeclaw Bear");
    assert!(c.subtypes.contains(&"Illusion".to_string()));
    assert!(c.subtypes.contains(&"Bear".to_string()));
    assert!(
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_))),
        "the sacrifice trigger"
    );
}

/// Rule 707.9d (its first example, Quicksilver Gargantuan): a copy "except
/// it's 7/7" of Tarmogoyf doesn't copy Tarmogoyf's characteristic-defining
/// ability: it's 7/7 whatever is in the graveyards.
#[test]
fn a_copy_with_set_power_and_toughness_drops_the_defining_ability() {
    let gargantuan = CardDefinition::creature(
        oracle("Gargantuan"),
        "Gargantuan",
        "{0}",
        &["Shapeshifter"],
        7,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            power_toughness: Some((7, 7)),
            ..Default::default()
        },
        then: None,
    }));
    let s = Scenario::new()
        .battlefield(P1, &[TARMOGOYF])
        .graveyard(P1, &[GRAY_OGRE, FOREST])
        .card_in_hand(P0, gargantuan)
        .build();
    let goyf = s.find_on_battlefield(P1, &TARMOGOYF).unwrap();
    assert_eq!(pt(&s, goyf), (Some(2), Some(3)));
    let s = cast_named(&s, P0, "Gargantuan", vec![]);
    let s = choose(&s, P0, vec![goyf]);
    let copy = *s.battlefield.last().unwrap();
    assert_eq!(s.characteristics(copy).unwrap().name, "Tarmogoyf");
    assert_eq!(pt(&s, copy), (Some(7), Some(7)));
    assert!(
        !s.abilities_of(copy).iter().any(|a| matches!(
            a,
            Ability::Static(StaticAbility::CharacteristicPowerToughness { .. })
        )),
        "no defining ability"
    );
}

/// Rules 604.3 / 113.6a: a characteristic-defining ability functions in
/// every zone: Tarmogoyf in a hand has its power and toughness.
#[test]
fn a_characteristic_defining_ability_works_outside_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[TARMOGOYF])
        .graveyard(P1, &[GRAY_OGRE, FOREST, LIGHTNING_BOLT])
        .build();
    let goyf = s.find_in_hand(P0, &TARMOGOYF).unwrap();
    assert_eq!(pt(&s, goyf), (Some(3), Some(4)));
}

/// Rule 611.2c (its second example's kind): an effect of a resolved spell
/// that changes no characteristics ("creatures without flying can't block
/// this turn", Seismic Stomp) changes the rules, so it covers a creature
/// that loses flying after it resolved.
#[test]
fn a_rules_changing_resolved_effect_covers_objects_that_match_later() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SEISMIC_STOMP])
        .mana(P0, ManaType::Red, 2)
        .card_in_hand(
            P0,
            target_becomes(
                "Clip Wings",
                CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                },
            ),
        )
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let s = resolve_top(&cast(&s, P0, &SEISMIC_STOMP, vec![], Payment::from_pool()));
    let s = cast_named(&s, P0, "Clip Wings", vec![Target::Object(angel)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[ogre], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: ogre,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "it has no flying now, so it can't block");
}

/// Rules 613.7f / 613.7a: a permanent gets a new timestamp as it's turned
/// face up, and so do its static abilities' effects: a face-down creature
/// with "creatures you control have flying", turned face up after "all
/// creatures lose flying" entered, wins over it.
#[test]
fn turning_face_up_gives_a_new_timestamp() {
    let morph = CardDefinition::creature(
        oracle("Wind Morph"),
        "Wind Morph",
        "{4}{G}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(Ability::morph("{G}"))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().you_control(),
        ability: Box::new(Ability::Keyword(Keyword::Flying)),
    }));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, GRAY_OGRE])
        .card_in_hand(P0, morph)
        .card_in_hand(P0, flying("Grounding", false))
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let card = s.find_in_hand_named(P0, "Wind Morph").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::tap(&forests[..3])
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let morph = *s.battlefield.last().unwrap();
    let ogre = s.find_on_battlefield(P0, &GRAY_OGRE).unwrap();
    let s = cast_named(&s, P0, "Grounding", vec![]);
    assert!(!s.has_keyword(ogre, Keyword::Flying));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, morph)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&forests[3..])
            })
            .build(),
    );
    assert!(
        s.has_keyword(ogre, Keyword::Flying),
        "its effect is now later"
    );
    assert!(s.has_keyword(morph, Keyword::Flying));
}

/// A 4/4 artifact creature with defender and "this creature has
/// indestructible as long as it has defender", written as a
/// condition on the static ability or a filter on what it applies to, and
/// "{0}: until end of turn, this creature loses defender and gains flying".
fn defender_gargoyle(conditional: bool) -> CardDefinition {
    let indestructible = StaticAbility::GrantAbility {
        filter: if conditional {
            ObjectFilter::attached_self()
        } else {
            ObjectFilter::attached_self().with_keyword(Keyword::Defender)
        },
        ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
    };
    let static_ability = if conditional {
        Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_keyword(Keyword::Defender),
            },
            indestructible,
        )
    } else {
        Ability::Static(indestructible)
    };
    CardDefinition::creature(OracleId::new("test-gargoyle"), "Gargoyle", "{0}", &[], 4, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(static_ability)
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Defender],
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
            ),
        ))
}

/// Rules 613.8a / 611.3a: "has indestructible as long as it has defender"
/// and a later "loses defender" are both layer 6 effects; the first
/// depends on the second (applying it changes whether the first applies),
/// so the loss applies first and the creature has neither defender nor
/// indestructible — written as a filter on what it applies to or as a
/// condition on the static ability.
#[test]
fn rule_613_8a_a_keyword_as_long_as_it_has_another_waits_for_its_removal() {
    for conditional in [false, true] {
        let s = Scenario::new()
            .permanent(P0, defender_gargoyle(conditional))
            .build();
        let g = s
            .find_on_battlefield(P0, &OracleId::new("test-gargoyle"))
            .unwrap();
        assert!(s.has_keyword(g, Keyword::Indestructible), "with defender");
        let s = resolve_top(&act(&s, GameAction::activate(P0, g, 2).build()));
        assert!(!s.has_keyword(g, Keyword::Defender));
        assert!(s.has_keyword(g, Keyword::Flying));
        assert!(
            !s.has_keyword(g, Keyword::Indestructible),
            "conditional: {conditional}"
        );
    }
}
