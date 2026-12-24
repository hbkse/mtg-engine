use crate::ids::BLUR_OF_HEROISM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Blur of Heroism: When this enchantment enters, draw a card.
// You may cast Hero spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLUR_OF_HEROISM, "Blur of Heroism", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        // Rule 609.4a: an "as though" permission.
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::in_zone(FilterZone::Any).subtype("Hero"),
        }))
}
