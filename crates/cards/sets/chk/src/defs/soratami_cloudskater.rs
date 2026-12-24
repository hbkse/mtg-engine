use crate::helpers::*;
use crate::ids::SORATAMI_CLOUDSKATER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Soratami Cloudskater: Flying
// {2}, Return a land you control to its owner's hand: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SORATAMI_CLOUDSKATER,
        "Soratami Cloudskater",
        "{1}{U}",
        &["Moonfolk", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            loot(),
        )
        .with_text(
            "{2}, Return a land you control to its owner's hand: Draw a card, then discard a card.",
        ),
    )
}
