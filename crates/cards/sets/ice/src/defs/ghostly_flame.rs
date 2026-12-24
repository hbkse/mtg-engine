use crate::ids::GHOSTLY_FLAME;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ghostly Flame: Black and/or red permanents and spells are colorless sources of damage.
pub fn card() -> CardDefinition {
    let black_or_red = |of: ObjectFilter| of.color(Color::Black).color(Color::Red);
    CardDefinition::enchantment(GHOSTLY_FLAME, "Ghostly Flame", "{B}{R}").with_ability(
        Ability::Static(StaticAbility::ColorlessDamageSources {
            what: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                black_or_red(ObjectFilter::permanent()),
                black_or_red(ObjectFilter::spell()),
            ]),
        }),
    )
}
