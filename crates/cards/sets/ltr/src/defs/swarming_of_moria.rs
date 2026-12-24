use crate::helpers::*;
use crate::ids::SWARMING_OF_MORIA;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Swarming of Moria: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWARMING_OF_MORIA, "Swarming of Moria", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("ltr", token_ids::TREASURE), 1),
            Effect::amass_you("Orc", 2),
        ]),
    )
}
