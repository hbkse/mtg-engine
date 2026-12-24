use crate::helpers::*;
use crate::ids::GOMA_FADA_VANGUARD;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goma Fada Vanguard: Whenever this creature attacks, target creature an opponent controls with power less than or equal to the number of Warriors you control can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOMA_FADA_VANGUARD,
        "Goma Fada Vanguard",
        "{1}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature().max_power_amount(
                count(ObjectFilter::permanent().subtype("Warrior").you_control()),
            ))],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever this creature attacks, target creature an opponent controls with power less than or equal to the number of Warriors you control can't block this turn."),
    )
}
