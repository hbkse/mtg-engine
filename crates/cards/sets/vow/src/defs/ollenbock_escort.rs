use crate::helpers::*;
use crate::ids::OLLENBOCK_ESCORT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ollenbock Escort: Vigilance
// Sacrifice this creature: Target creature you control with a +1/+1 counter on it gains lifelink and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OLLENBOCK_ESCORT, "Ollenbock Escort", "{W}", &["Human", "Cleric"], 1, 1)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(
                    creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                )],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                ]),
            )
            .with_text("Sacrifice this creature: Target creature you control with a +1/+1 counter on it gains lifelink and indestructible until end of turn."),
        )
}
