use crate::helpers::*;
use crate::ids::SLIME_MOLDING;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Slime Molding: Create an X/X green Ooze creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLIME_MOLDING, "Slime Molding", "{X}{G}").spell(
        vec![],
        Effect::sized_tokens(
            token("rtr", token_ids::OOZE_X_X_GREEN),
            Amount::Fixed(1),
            Amount::X,
        ),
    )
}
