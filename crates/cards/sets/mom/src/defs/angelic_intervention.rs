use crate::helpers::*;
use crate::ids::ANGELIC_INTERVENTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Angelic Intervention: Target creature or planeswalker you control gains protection from colorless or from the color of your choice until end of turn. If it's a creature, put a +1/+1 counter on it. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything with that quality.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANGELIC_INTERVENTION, "Angelic Intervention", "{1}{W}").spell(
        vec![TargetSpec::object(creature_or_planeswalker().you_control())],
        Effect::seq(vec![
            Effect::ChoiceOf(vec![
                // Rule 105.2c: colorless is a lack of color.
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).with(
                        mtg_engine_core::target::Predicate::ColorCount {
                            min: None,
                            max: Some(0),
                        },
                    )),
                )
                .worded("Protection from colorless"),
                Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
                        ),
                    ),
                ])
                .worded("Protection from the color of your choice"),
            ]),
            Effect::when(
                mtg_engine_core::effect::Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                },
                plus_one_counter(Objects::Target(0)),
            ),
        ]),
    )
}
