use crate::ids::DICTATE_OF_KRUPHIX;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Dictate of Kruphix: Flash. At the beginning of each player's draw step, that player draws an additional card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DICTATE_OF_KRUPHIX, "Dictate of Kruphix", "{1}{U}{U}")
        .with_keywords(&[Flash])
        .with_ability(Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Any),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        ).with_text("At the beginning of each player's draw step, that player draws an additional card."))
}
