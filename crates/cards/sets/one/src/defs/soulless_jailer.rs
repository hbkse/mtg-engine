use crate::ids::SOULLESS_JAILER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Soulless Jailer: Permanent cards in graveyards can't enter the battlefield.
// Players can't cast noncreature spells from graveyards or exile.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULLESS_JAILER,
        "Soulless Jailer",
        "{2}",
        &["Phyrexian", "Golem"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::cant_enter_battlefield(
        ObjectFilter::card_in_graveyard().any_type(&CardType::PERMANENT_TYPES),
    )))
    .with_ability(Ability::Static(StaticAbility::cant_cast_from(
        ObjectFilter::in_zone(FilterZone::Any)
            .not_type(CardType::Creature)
            .any_of(vec![
                ObjectFilter::card_in_graveyard(),
                ObjectFilter::card_in_exile(),
            ]),
    )))
}
