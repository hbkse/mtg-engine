use crate::helpers::*;
use crate::ids::MIRKWOOD_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mirkwood Spider: Deathtouch
// Whenever this creature attacks, target legendary creature you control gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRKWOOD_SPIDER, "Mirkwood Spider", "{G}", &["Spider"], 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    creatures_you_control().supertype(Supertype::Legendary),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            )
            .with_text("Whenever this creature attacks, target legendary creature you control gains deathtouch until end of turn."),
        )
}
