use crate::helpers::*;
use crate::ids::GARY_CLONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Gary Clone: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Whenever this creature attacks, each creature you control named Gary Clone gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GARY_CLONE, "Gary Clone", "{1}{W}", &["Human", "Citizen"], 1, 3)
        .squad("{2}")
        .with_ability(
            Ability::when_attacks(pump_all(creatures_you_control().named("Gary Clone"), Amount::Fixed(1)))
                .with_text("Whenever this creature attacks, each creature you control named Gary Clone gets +1/+0 until end of turn."),
        )
}
