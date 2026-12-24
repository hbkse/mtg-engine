use crate::helpers::*;
use crate::ids::RUTHLESS_KNAVE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ruthless Knave: {2}{B}, Sacrifice a creature: Create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// Sacrifice three Treasures: Draw a card.
pub fn card() -> CardDefinition {
    let treasure = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure"));
    CardDefinition::creature(
        RUTHLESS_KNAVE,
        "Ruthless Knave",
        "{2}{B}",
        &["Orc", "Pirate"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![],
            Effect::create_tokens(token("xln", token_ids::TREASURE), 2),
        )
        .with_text("{2}{B}, Sacrifice a creature: Create two Treasure tokens."),
    )
    .with_ability(
        Ability::activated(
            // Three sacrifices, each a different Treasure.
            vec![treasure(), treasure(), treasure()],
            vec![],
            Effect::draw(1),
        )
        .with_text("Sacrifice three Treasures: Draw a card."),
    )
}
