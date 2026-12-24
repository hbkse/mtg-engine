use crate::helpers::*;
use crate::ids::STALACTITE_DAGGER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Stalactite Dagger: When this Equipment enters, create a 1/1 colorless Shapeshifter creature token with changeling. (It's every creature type.)
// Equipped creature gets +1/+1 and is all creature types.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(STALACTITE_DAGGER, "Stalactite Dagger", "{2}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("ecl", token_ids::SHAPESHIFTER_1_1_COLORLESS),
                1,
            ))
            .with_text("When this Equipment enters, create a 1/1 colorless Shapeshifter creature token with changeling."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(becomes(CharacteristicChanges {
            all_creature_types: true,
            ..Default::default()
        }))
}
