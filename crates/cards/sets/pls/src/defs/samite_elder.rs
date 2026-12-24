use crate::helpers::*;
use crate::ids::SAMITE_ELDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Samite Elder: {T}: Choose target permanent you control. Creatures you control gain protection from each of that permanent's colors until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAMITE_ELDER, "Samite Elder", "{2}{W}", &["Human", "Cleric"], 1, 2).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
            // Rule 608.2h: its colors as this resolves.
            Effect::seq(
                Color::ALL
                    .iter()
                    .map(|c| {
                        Effect::when(
                            Condition::Matches {
                                what: Objects::Target(0),
                                filter: ObjectFilter::permanent().color(*c),
                            },
                            Effect::gain_ability(
                                Objects::Matching(creatures_you_control()),
                                Ability::ProtectionFrom(
                                    ObjectFilter::in_zone(FilterZone::Any).color(*c),
                                ),
                            ),
                        )
                    })
                    .collect(),
            ),
        )
        .with_text("{T}: Choose target permanent you control. Creatures you control gain protection from each of that permanent's colors until end of turn."),
    )
}
