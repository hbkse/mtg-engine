use crate::ids::VERNAL_EQUINOX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Vernal Equinox: Any player may cast creature and enchantment spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VERNAL_EQUINOX, "Vernal Equinox", "{3}{G}").with_ability(
        Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell()
                .any_type(&[CardType::Creature, CardType::Enchantment])
                .for_any_player(),
        }),
    )
}
