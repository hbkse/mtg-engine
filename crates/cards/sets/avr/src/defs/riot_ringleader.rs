use crate::helpers::*;
use crate::ids::RIOT_RINGLEADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Riot Ringleader: Whenever this creature attacks, Human creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIOT_RINGLEADER, "Riot Ringleader", "{2}{R}", &["Human", "Warrior"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            pump_all(creatures_you_control().subtype("Human"), Amount::Fixed(1)),
        )
        .with_text("Whenever this creature attacks, Human creatures you control get +1/+0 until end of turn."),
    )
}
