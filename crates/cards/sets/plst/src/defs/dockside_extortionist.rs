use crate::helpers::*;
use crate::ids::DOCKSIDE_EXTORTIONIST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dockside Extortionist: When this creature enters, create X Treasure tokens, where X is the number of artifacts and enchantments your opponents control. (Treasure tokens are artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(DOCKSIDE_EXTORTIONIST, "Dockside Extortionist", "{1}{R}", &["Goblin", "Pirate"], 1, 2)
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("c19", token_ids::TREASURE),
            // An artifact enchantment counts once.
            count(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Enchantment])
                    .opponent_controls(),
            ),
        ))
        .with_text("When this creature enters, create X Treasure tokens, where X is the number of artifacts and enchantments your opponents control."),
    )
}
