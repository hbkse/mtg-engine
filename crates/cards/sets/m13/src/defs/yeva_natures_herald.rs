use crate::ids::YEVA_NATURES_HERALD;
use mtg_engine_core::ability::{Ability, Keyword::Flash, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Yeva, Nature's Herald: Flash (You may cast this spell any time you could cast an instant.)
// You may cast green creature spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YEVA_NATURES_HERALD,
        "Yeva, Nature's Herald",
        "{2}{G}{G}",
        &["Elf", "Shaman"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::in_zone(FilterZone::Any)
            .with_type(CardType::Creature)
            .color(Color::Green),
    }))
}
