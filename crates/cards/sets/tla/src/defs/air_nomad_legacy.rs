use crate::helpers::create_clue;
use crate::ids::AIR_NOMAD_LEGACY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Air Nomad Legacy: When this enchantment enters, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Creatures you control with flying get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AIR_NOMAD_LEGACY, "Air Nomad Legacy", "{W}{U}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], create_clue())
                .with_text("When this enchantment enters, create a Clue token."),
        )
        .with_ability(Ability::anthem(
            ObjectFilter::creature()
                .you_control()
                .with_keyword(Keyword::Flying),
            1,
            1,
        ))
}
