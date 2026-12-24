use crate::helpers::*;
use crate::ids::INFANTRY_SHIELD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Infantry Shield: Equipped creature has menace and mobilize X, where X is its power. (Whenever it attacks, create X tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the next end step.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(INFANTRY_SHIELD, "Infantry Shield", "{2}{R}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
        // Its "this" is the creature that has it (rule 113.7), its power as
        // the ability resolves (608.2h).
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::mobilize_x(
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                "its power",
            ),
        ))
}
