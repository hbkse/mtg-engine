use crate::helpers::*;
use crate::ids::SEEKER_OF_SUNLIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Seeker of Sunlight: {2}{G}: This creature explores. Activate only as a sorcery. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEKER_OF_SUNLIGHT,
        "Seeker of Sunlight",
        "{G}",
        &["Merfolk", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_sorcery(vec![mana("{2}{G}")], vec![], Effect::explore())
            .with_text("{2}{G}: This creature explores. Activate only as a sorcery."),
    )
}
