use crate::helpers::*;
use crate::ids::GOLD_PAN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gold Pan: When this Equipment enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GOLD_PAN, "Gold Pan", "{2}", "{1}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("otj", token_ids::TREASURE), 1))
                .with_text("When this Equipment enters, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
