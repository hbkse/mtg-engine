use crate::helpers::*;
use crate::ids::VIRAL_SPAWNING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Viral Spawning: Create a 3/3 green Phyrexian Beast creature token with toxic 1. (Players dealt combat damage by it also get a poison counter.)
// Corrupted — As long as an opponent has three or more poison counters and this card is in your graveyard, it has flashback {2}{G}. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VIRAL_SPAWNING, "Viral Spawning", "{2}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("one", token_ids::PHYREXIAN_BEAST_3_3_GREEN), 1),
        )
        // Rules 113.6b / 611.3a / 702.34a.
        .with_ability(Ability::flashback_as_long_as(corrupted(), "{2}{G}"))
}
