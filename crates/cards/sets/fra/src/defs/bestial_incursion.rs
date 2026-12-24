use crate::helpers::*;
use crate::ids::BESTIAL_INCURSION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bestial Incursion: Create a 4/4 green Beast creature token with trample.
// Flashback {5}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BESTIAL_INCURSION, "Bestial Incursion", "{3}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("fra", token_ids::BEAST_4_4_GREEN_TRAMPLE), 1),
        )
        .with_ability(Ability::flashback("{5}{G}"))
}
