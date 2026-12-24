use crate::helpers::*;
use crate::ids::CONQUERORS_FLAIL;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Conqueror's Flail: Equipped creature gets +1/+1 for each color among permanents you control.
// As long as this Equipment is attached to a creature, your opponents can't cast spells during your turn.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CONQUERORS_FLAIL, "Conqueror's Flail", "{2}", "{2}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: vivid(),
            toughness: vivid(),
        }))
        .with_ability(self_static(
            Condition::All(vec![
                Condition::YourTurn,
                Condition::Matches {
                    what: Objects::Attached,
                    filter: ObjectFilter::creature(),
                },
            ]),
            StaticAbility::CantCast {
                spells: ObjectFilter::spell(),
                casters: Who::Opponent,
            },
        ))
}
