use crate::helpers::*;
use crate::ids::OMEN_OF_THE_SEA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Omen of the Sea: Flash
// When this enchantment enters, scry 2, then draw a card.
// {2}{U}, Sacrifice this enchantment: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMEN_OF_THE_SEA, "Omen of the Sea", "{1}{U}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::scry(2), Effect::draw(1)]))
                .with_text("When this enchantment enters, scry 2, then draw a card."),
        )
        .with_ability(omen_scry("{2}{U}"))
}
