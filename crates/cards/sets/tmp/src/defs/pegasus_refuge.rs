use crate::helpers::*;
use crate::ids::PEGASUS_REFUGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pegasus Refuge: {2}, Discard a card: Create a 1/1 white Pegasus creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PEGASUS_REFUGE, "Pegasus Refuge", "{3}{W}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("cma", token_ids::PEGASUS_1_1_WHITE), 1),
        )
        .with_text("{2}, Discard a card: Create a 1/1 white Pegasus creature token with flying."),
    )
}
