use crate::ids::SONG_OF_SERENITY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Song of Serenity: Creatures that are enchanted can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SONG_OF_SERENITY, "Song of Serenity", "{1}{G}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().enchanted(true),
            restriction: Restriction::CantAttackOrBlock,
        }),
    )
}
