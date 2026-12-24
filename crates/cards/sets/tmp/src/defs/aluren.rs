use crate::ids::ALUREN;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Aluren: Any player may cast creature spells with mana value 3 or less without paying their mana costs and as though they had flash.
// Rules 118.9 / 601.3c: the flash comes only with not paying the mana cost
// (paying it, the spell is cast normally); judged as proposed (601.3b), X
// being 0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALUREN, "Aluren", "{2}{G}{G}").with_ability(Ability::Static(
        StaticAbility::cast_without_paying_mana_cost_as_though_flash(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .max_mana_value(3),
            Who::Any,
        ),
    ))
}
