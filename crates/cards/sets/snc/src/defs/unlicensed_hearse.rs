use crate::helpers::*;
use crate::ids::UNLICENSED_HEARSE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unlicensed Hearse: {T}: Exile up to two target cards from a single graveyard.
// Unlicensed Hearse's power and toughness are each equal to the number of cards exiled with it.
// Crew 2
pub fn card() -> CardDefinition {
    let exiled = || count(ObjectFilter::card_in_exile().exiled_with_source());
    CardDefinition::artifact(UNLICENSED_HEARSE, "Unlicensed Hearse", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: exiled(),
                toughness: exiled(),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![
                    TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                    TargetSpec::object(ObjectFilter::card_in_graveyard())
                        .optional()
                        .same_zone_as(0),
                ],
                Effect::seq(vec![
                    Effect::ExileWithSource(Objects::Target(0)),
                    Effect::ExileWithSource(Objects::Target(1)),
                ]),
            )
            .with_text("{T}: Exile up to two target cards from a single graveyard."),
        )
        .with_ability(Ability::crew(2))
}
