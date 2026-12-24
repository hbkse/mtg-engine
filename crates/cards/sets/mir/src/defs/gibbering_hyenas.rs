use crate::ids::GIBBERING_HYENAS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Gibbering Hyenas: This creature can't block black creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIBBERING_HYENAS,
        "Gibbering Hyenas",
        "{2}{G}",
        &["Hyena"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().color(Color::Black)),
    }))
}
