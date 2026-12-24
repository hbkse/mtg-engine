use crate::helpers::*;
use crate::ids::GILDED_PINIONS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gilded Pinions: When this Equipment enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Equipped creature has flying.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GILDED_PINIONS, "Gilded Pinions", "{2}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("snc", token_ids::TREASURE), 1))
                .with_text("When this Equipment enters, create a Treasure token."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
