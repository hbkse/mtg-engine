use crate::helpers::*;
use crate::ids::CENTAUR_GLADE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Centaur Glade: {2}{G}{G}: Create a 3/3 green Centaur creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CENTAUR_GLADE, "Centaur Glade", "{3}{G}{G}").with_ability(
        Ability::activated(
            vec![mana("{2}{G}{G}")],
            vec![],
            Effect::create_tokens(token("ons", token_ids::CENTAUR_3_3_GREEN), 1),
        )
        .with_text("{2}{G}{G}: Create a 3/3 green Centaur creature token."),
    )
}
