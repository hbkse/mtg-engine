use crate::helpers::*;
use crate::ids::TSABO_TAVOC;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tsabo Tavoc: First strike, protection from legendary creatures
// {B}{B}, {T}: Destroy target legendary creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TSABO_TAVOC,
        "Tsabo Tavoc",
        "{5}{B}{R}",
        &["Phyrexian", "Horror"],
        7,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    // Rule 702.16a.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any)
            .with_type(CardType::Creature)
            .supertype(Supertype::Legendary),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().supertype(Supertype::Legendary),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("{B}{B}, {T}: Destroy target legendary creature. It can't be regenerated."),
    )
}
