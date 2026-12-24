use crate::helpers::*;
use crate::ids::SPARKHUNTER_MASTICORE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Indestructible};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sparkhunter Masticore: As an additional cost to cast this spell, discard a card.
// Protection from planeswalkers
// {1}: This creature deals 1 damage to target planeswalker.
// {3}: This creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARKHUNTER_MASTICORE,
        "Sparkhunter Masticore",
        "{3}",
        &["Masticore"],
        3,
        4,
    )
    .also_type(Artifact)
    .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
    // Rule 702.16: protection from a card type.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(Planeswalker),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Planeswalker),
            )],
            Effect::damage(1, 0),
        )
        .with_text("{1}: This creature deals 1 damage to target planeswalker."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::gain_keyword(Objects::This, Indestructible),
        )
        .with_text("{3}: This creature gains indestructible until end of turn."),
    )
}
