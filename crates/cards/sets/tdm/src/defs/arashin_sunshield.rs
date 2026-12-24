use crate::helpers::*;
use crate::ids::ARASHIN_SUNSHIELD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arashin Sunshield: When this creature enters, exile up to two target cards from a single graveyard.
// {W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARASHIN_SUNSHIELD,
        "Arashin Sunshield",
        "{3}{W}",
        &["Human", "Warrior"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .same_zone_as(0),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::exile(Objects::Target(1)),
            ]),
        )
        .with_text(
            "When this creature enters, exile up to two target cards from a single graveyard.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    )
}
