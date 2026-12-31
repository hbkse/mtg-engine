use crate::helpers::*;
use crate::ids::OMEN_OF_THE_HUNT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Omen of the Hunt: Flash
// When this enchantment enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// {2}{G}, Sacrifice this enchantment: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMEN_OF_THE_HUNT, "Omen of the Hunt", "{2}{G}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(Effect::Optional { effect: Box::new(Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::BattlefieldTapped,
            )) })
            .with_text("When this enchantment enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(omen_scry("{2}{G}"))
}
