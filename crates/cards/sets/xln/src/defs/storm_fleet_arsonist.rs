use crate::ids::STORM_FLEET_ARSONIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Storm Fleet Arsonist: Raid — When this creature enters, if you attacked this turn, target opponent sacrifices a permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_FLEET_ARSONIST,
        "Storm Fleet Arsonist",
        "{4}{R}",
        &["Orc", "Pirate"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::you_attacked_this_turn(),
            vec![TargetSpec::opponent()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::permanent(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Raid — When this creature enters, if you attacked this turn, target opponent sacrifices a permanent of their choice."),
    )
}
