use crate::helpers::*;
use crate::ids::ETHERIUM_ASTROLABE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Etherium Astrolabe: Flash
// {B}, {T}, Sacrifice an artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ETHERIUM_ASTROLABE, "Etherium Astrolabe", "{2}{U}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{B}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{B}, {T}, Sacrifice an artifact: Draw a card."),
        )
}
