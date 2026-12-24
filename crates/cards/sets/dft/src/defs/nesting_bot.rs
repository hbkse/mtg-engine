use crate::helpers::*;
use crate::ids::NESTING_BOT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Nesting Bot: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// When this creature dies, create a 1/1 colorless Servo artifact creature token.
// Max speed — This creature gets +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NESTING_BOT, "Nesting Bot", "{W}", &["Robot"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::create_tokens(token("dft", token_ids::SERVO), 1),
            )
            .with_text(
                "When this creature dies, create a 1/1 colorless Servo artifact creature token.",
            ),
        )
        .with_ability(Ability::max_speed(Ability::anthem(
            ObjectFilter::attached_self(),
            1,
            0,
        )))
}
