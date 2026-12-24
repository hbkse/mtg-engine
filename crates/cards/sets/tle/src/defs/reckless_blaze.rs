use crate::helpers::*;
use crate::ids::RECKLESS_BLAZE;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Reckless Blaze: Reckless Blaze deals 5 damage to each creature. Whenever a creature you control dealt damage this way dies this turn, add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECKLESS_BLAZE, "Reckless Blaze", "{3}{R}{R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::damage(5, DamageTo::Each(ObjectFilter::creature())).named("damaged"),
                // Rule 603.7b: it triggers each time this turn.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                        creatures_you_control().among(Objects::named("damaged")),
                    ))),
                    Effect::add_mana(ManaType::Red),
                ),
            ]),
        )
}
