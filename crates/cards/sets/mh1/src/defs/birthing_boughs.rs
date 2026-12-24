use crate::helpers::*;
use crate::ids::BIRTHING_BOUGHS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Birthing Boughs: {4}, {T}: Create a 2/2 colorless Shapeshifter creature token with changeling. (It is every creature type.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BIRTHING_BOUGHS, "Birthing Boughs", "{3}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("mh1", token_ids::SHAPESHIFTER_2_2_COLORLESS), 1),
        )
        .with_text("{4}, {T}: Create a 2/2 colorless Shapeshifter creature token with changeling."),
    )
}
