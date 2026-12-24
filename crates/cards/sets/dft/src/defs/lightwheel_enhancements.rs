use crate::ids::LIGHTWHEEL_ENHANCEMENTS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lightwheel Enhancements: Enchant creature or Vehicle
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Enchanted permanent gets +1/+1 and has vigilance.
// Max speed — You may cast this card from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LIGHTWHEEL_ENHANCEMENTS,
        "Lightwheel Enhancements",
        "{W}",
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature(),
            ObjectFilter::permanent().subtype("Vehicle"),
        ]),
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    // Rule 702.178b: it works from the graveyard, by its owner's speed.
    .with_ability(Ability::max_speed(Ability::CastFromGraveyardWithCosts(
        vec![],
    )))
}
