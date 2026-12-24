use crate::ids::ALTAR_OF_THE_BROOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Altar of the Brood: Whenever another permanent you control enters, each opponent mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALTAR_OF_THE_BROOD, "Altar of the Brood", "{1}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().other()),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever another permanent you control enters, each opponent mills a card."),
    )
}
