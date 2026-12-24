use crate::helpers::*;
use crate::ids::STEWARD_OF_THE_HARVEST;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Steward of the Harvest: When this creature enters, exile up to three target land cards from your graveyard.
// Creatures you control have all activated abilities of all land cards exiled with this creature.
pub fn card() -> CardDefinition {
    let land_card = |zone| ObjectFilter::in_zone(zone).with_type(CardType::Land);
    CardDefinition::creature(
        STEWARD_OF_THE_HARVEST,
        "Steward of the Harvest",
        "{3}{G}",
        &["Human", "Druid"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(land_card(FilterZone::Graveyard).you_own())
                    .up_to(Amount::Fixed(3)),
            ],
            Effect::ExileWithSource(Objects::EachTarget),
        )
        .with_text(
            "When this creature enters, exile up to three target land cards from your graveyard.",
        ),
    )
    // Rules 613.1f, 607.2a: the cards its first ability exiled; a basic
    // land type's mana ability is one of them (305.6).
    .with_ability(Ability::Static(
        StaticAbility::has_abilities_of(land_card(FilterZone::Exile).exiled_with_source(), false)
            .given_to(creatures_you_control()),
    ))
}
