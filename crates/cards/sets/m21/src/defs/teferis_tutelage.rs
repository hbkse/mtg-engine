use crate::helpers::*;
use crate::ids::TEFERIS_TUTELAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Teferi's Tutelage: When this enchantment enters, draw a card, then discard a card.
// Whenever you draw a card, target opponent mills two cards. (They put the top two cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEFERIS_TUTELAGE, "Teferi's Tutelage", "{2}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![Effect::draw(1), discard_for(1, PlayerRef::Controller)]),
            )
            .with_text("When this enchantment enters, draw a card, then discard a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, None),
                vec![TargetSpec::opponent()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            )
            .with_text("Whenever you draw a card, target opponent mills two cards."),
        )
}
