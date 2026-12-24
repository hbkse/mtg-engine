use crate::helpers::*;
use crate::ids::SCENT_OF_CINDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Scent of Cinder: Reveal any number of red cards in your hand. Scent of Cinder deals X damage to any target, where X is the number of cards revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCENT_OF_CINDER, "Scent of Cinder", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            reveal_any_number(cards_of(Color::Red)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: cards_revealed(),
            },
        ]),
    )
}
