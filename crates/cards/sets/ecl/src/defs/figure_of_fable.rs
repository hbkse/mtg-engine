use crate::helpers::strings;
use crate::ids::FIGURE_OF_FABLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Figure of Fable: {G/W}: This creature becomes a Kithkin Scout with base power and toughness 2/3.
// {1}{G/W}{G/W}: If this creature is a Scout, it becomes a Kithkin Soldier with base power and toughness 4/5.
// {3}{G/W}{G/W}{G/W}: If this creature is a Soldier, it becomes a Kithkin Avatar with base power and toughness 7/8 and protection from each of your opponents.
pub fn card() -> CardDefinition {
    // "Becomes a Kithkin [type] with base power and toughness P/T" (613.1d,
    // 613.4b), with no duration: it lasts indefinitely (611.2a).
    let becomes = |subtype: &str, pt: (i32, i32), add_abilities: Vec<Ability>| Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_subtypes: Some(strings(&["Kithkin", subtype])),
            set_base_pt: Some(pt),
            add_abilities,
            ..Default::default()
        }),
        until_end_of_turn: false,
    };
    let if_it_is = |subtype: &str, effect: Effect| {
        Effect::when(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().subtype(subtype),
            },
            effect,
        )
    };
    let mana = |c: &str| Cost::Mana(ManaCost::parse(c).unwrap());
    CardDefinition::creature(
        FIGURE_OF_FABLE,
        "Figure of Fable",
        "{G/W}",
        &["Kithkin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{G/W}")], vec![], becomes("Scout", (2, 3), vec![]))
            .with_text("{G/W}: This creature becomes a Kithkin Scout with base power and toughness 2/3."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G/W}{G/W}")],
            vec![],
            if_it_is("Scout", becomes("Soldier", (4, 5), vec![])),
        )
        .with_text("{1}{G/W}{G/W}: If this creature is a Scout, it becomes a Kithkin Soldier with base power and toughness 4/5."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G/W}{G/W}{G/W}")],
            vec![],
            if_it_is(
                "Soldier",
                becomes(
                    "Avatar",
                    (7, 8),
                    // 702.16k: protection from each of your opponents.
                    vec![Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any).opponent_controls(),
                    )],
                ),
            ),
        )
        .with_text("{3}{G/W}{G/W}{G/W}: If this creature is a Soldier, it becomes a Kithkin Avatar with base power and toughness 7/8 and protection from each of your opponents."),
    )
}
