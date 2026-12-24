use crate::helpers::*;
use crate::ids::BEACON_OF_CREATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Beacon of Creation: Create a 1/1 green Insect creature token for each Forest you control. Shuffle Beacon of Creation into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BEACON_OF_CREATION, "Beacon of Creation", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("5dn", token_ids::INSECT_1_1_GREEN),
                count(ObjectFilter::permanent().subtype("Forest").you_control()),
            ),
            shuffle_this_in(),
        ]),
    )
}
