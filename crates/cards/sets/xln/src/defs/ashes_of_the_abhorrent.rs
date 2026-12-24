use crate::ids::ASHES_OF_THE_ABHORRENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ashes of the Abhorrent: Players can't cast spells from graveyards or activate abilities of cards in graveyards.
// Whenever a creature dies, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASHES_OF_THE_ABHORRENT, "Ashes of the Abhorrent", "{1}{W}")
        .with_ability(Ability::Static(StaticAbility::cant_cast_from(
            ObjectFilter::in_zone(FilterZone::Graveyard),
        )))
        // Rules 602.5 / 113.6: only sources in a graveyard.
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::in_zone(FilterZone::Graveyard),
        )))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature dies, you gain 1 life."),
        )
}
