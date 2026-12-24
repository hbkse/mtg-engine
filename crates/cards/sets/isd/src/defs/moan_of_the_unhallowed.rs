use crate::helpers::*;
use crate::ids::MOAN_OF_THE_UNHALLOWED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use crate::token_ids;

// Moan of the Unhallowed: Create two 2/2 black Zombie creature tokens.
// Flashback {5}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        MOAN_OF_THE_UNHALLOWED,
        "Moan of the Unhallowed",
        "{2}{B}{B}",
    )
    .with_ability(Ability::flashback("{5}{B}{B}"))
    .spell(
        vec![],
        Effect::create_tokens(token("isd", token_ids::ZOMBIE_2_2_BLACK), 2),
    )
}
