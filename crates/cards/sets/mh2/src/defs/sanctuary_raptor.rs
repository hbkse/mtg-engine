use crate::helpers::*;
use crate::ids::SANCTUARY_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sanctuary Raptor: Flying
// Whenever this creature attacks, if you control three or more tokens, this creature gets +2/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SANCTUARY_RAPTOR, "Sanctuary Raptor", "{3}", &["Bird"], 2, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_attacks(),
                control_at_least(ObjectFilter::permanent().token(true), 3),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 0),
                    Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                ]),
            )
            .with_text("Whenever this creature attacks, if you control three or more tokens, this creature gets +2/+0 and gains first strike until end of turn."),
        )
}
