use crate::ids::GANG_UP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gang Up: Assist (Another player can pay up to {X} of this spell's cost. You choose the value of X.)
// Destroy target creature with power X or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GANG_UP, "Gang Up", "{X}{B}")
        .with_ability(Ability::assist())
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::X),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
