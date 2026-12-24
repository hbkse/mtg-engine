use crate::helpers::*;
use crate::ids::TERRITORIAL_BOAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Territorial Boar: Whenever a creature you control with power 4 or greater enters, this creature gets +1/+1 and gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERRITORIAL_BOAR, "Territorial Boar", "{1}{G}", &["Boar"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().min_power(4)),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 1),
                    Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                ]),
            )
            .with_text("Whenever a creature you control with power 4 or greater enters, this creature gets +1/+1 and gains vigilance until end of turn."),
        )
}
