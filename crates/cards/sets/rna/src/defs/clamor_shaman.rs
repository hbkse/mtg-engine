use crate::helpers::*;
use crate::ids::CLAMOR_SHAMAN;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Clamor Shaman: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Whenever this creature attacks, target creature an opponent controls can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLAMOR_SHAMAN,
        "Clamor Shaman",
        "{2}{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::riot())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever this creature attacks, target creature an opponent controls can't block this turn."),
    )
}
