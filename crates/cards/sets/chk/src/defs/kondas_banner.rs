use crate::ids::KONDAS_BANNER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::SharedQuality;

// Konda's Banner: Konda's Banner can be attached only to a legendary creature.
// Creatures that share a color with equipped creature get +1/+1.
// Creatures that share a creature type with equipped creature get +1/+1.
// Equip {2}
pub fn card() -> CardDefinition {
    let sharing = |quality| {
        Ability::anthem(
            ObjectFilter::creature().shares(quality, ObjectFilter::attached()),
            1,
            1,
        )
    };
    CardDefinition::artifact(KONDAS_BANNER, "Konda's Banner", "{2}")
        .with_subtypes(&["Equipment"])
        .legendary()
        .with_ability(Ability::equip("{2}"))
        // Rules 301.5c, 701.3b, 704.5n.
        .with_ability(Ability::Static(StaticAbility::AttachOnlyTo(
            ObjectFilter::creature().supertype(Supertype::Legendary),
        )))
        .with_ability(sharing(SharedQuality::Color))
        .with_ability(sharing(SharedQuality::CreatureType))
}
