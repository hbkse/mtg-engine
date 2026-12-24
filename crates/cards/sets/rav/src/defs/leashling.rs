use crate::ids::LEASHLING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Leashling: Put a card from your hand on top of your library: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEASHLING, "Leashling", "{6}", &["Dog"], 3, 3).also_type(CardType::Artifact).with_ability(
        Ability::activated(
            vec![Cost::put_on_top_of_library(
                ObjectFilter::card_in_hand().you_own(),
                1,
            )],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Put a card from your hand on top of your library: Return this creature to its owner's hand."),
    )
}
