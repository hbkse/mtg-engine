use crate::helpers::*;
use crate::ids::RAZOR_BARRIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Razor Barrier: Target permanent you control gains protection from artifacts or from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAZOR_BARRIER, "Razor Barrier", "{1}{W}").spell(
        vec![TargetSpec::permanent().you_control()],
        Effect::ChoiceOf(vec![
            Effect::gain_ability(Objects::Target(0), protection_from_artifacts())
                .worded("Protection from artifacts"),
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ])
            .worded("Protection from the color of your choice"),
        ]),
    )
}
