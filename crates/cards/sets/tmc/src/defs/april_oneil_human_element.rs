use crate::helpers::*;
use crate::ids::APRIL_ONEIL_HUMAN_ELEMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// April O'Neil, Human Element: Whenever a player casts an artifact, instant, or sorcery spell, you create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(APRIL_ONEIL_HUMAN_ELEMENT, "April O'Neil, Human Element", "{3}{U}", &["Human", "Detective"], 2, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Any,
                    ObjectFilter::spell().any_type(&[
                        CardType::Artifact,
                        CardType::Instant,
                        CardType::Sorcery,
                    ]),
                ),
                vec![],
                Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
            )
            .with_text("Whenever a player casts an artifact, instant, or sorcery spell, you create a Mutagen token."),
        )
}
