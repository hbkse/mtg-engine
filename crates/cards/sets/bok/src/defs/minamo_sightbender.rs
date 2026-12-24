use crate::helpers::*;
use crate::ids::MINAMO_SIGHTBENDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Minamo Sightbender: {X}, {T}: Target creature with power X or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINAMO_SIGHTBENDER,
        "Minamo Sightbender",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::X),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{X}, {T}: Target creature with power X or less can't be blocked this turn."),
    )
}
