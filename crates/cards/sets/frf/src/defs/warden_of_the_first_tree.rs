use crate::helpers::*;
use crate::ids::WARDEN_OF_THE_FIRST_TREE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Warden of the First Tree: {1}{W/B}: This creature becomes a Human Warrior with base power and toughness 3/3.
// {2}{W/B}{W/B}: If this creature is a Warrior, it becomes a Human Spirit Warrior with trample and lifelink.
// {3}{W/B}{W/B}{W/B}: If this creature is a Spirit, put five +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARDEN_OF_THE_FIRST_TREE, "Warden of the First Tree", "{G}", &["Human"], 1, 1)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W/B}")],
            vec![],
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(strings(&["Human", "Warrior"])),
                    set_base_pt: Some((3, 3)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("{1}{W/B}: This creature becomes a Human Warrior with base power and toughness 3/3."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W/B}{W/B}")],
            vec![],
            Effect::when(
                Condition::Matches { what: Objects::This, filter: ObjectFilter::creature().subtype("Warrior") },
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(strings(&["Human", "Spirit", "Warrior"])),
                        add_abilities: vec![Ability::Keyword(Keyword::Trample), Ability::Keyword(Keyword::Lifelink)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ),
        )
        .with_text("{2}{W/B}{W/B}: If this creature is a Warrior, it becomes a Human Spirit Warrior with trample and lifelink."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W/B}{W/B}{W/B}")],
            vec![],
            Effect::when(
                Condition::Matches { what: Objects::This, filter: ObjectFilter::creature().subtype("Spirit") },
                Effect::PutCounters { on: Objects::This, counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(5) },
            ),
        )
        .with_text("{3}{W/B}{W/B}{W/B}: If this creature is a Spirit, put five +1/+1 counters on it."),
    )
}
