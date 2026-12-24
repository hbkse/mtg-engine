use crate::helpers::*;
use crate::ids::THE_EVER_CHANGING_DANE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Ever-Changing 'Dane: {1}, Sacrifice another creature: The Ever-Changing 'Dane becomes a copy of the sacrificed creature, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_EVER_CHANGING_DANE,
        "The Ever-Changing 'Dane",
        "{W}{U}{B}",
        &["Shapeshifter"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::creature().other()),
            ],
            vec![],
            // Rules 707.2, 707.9a, 608.2h: as it last existed.
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::PermanentsPaidForCost,
                except: CopyExceptions::default(),
                keep_this_ability: true,
                until_end_of_turn: false,
            },
        )
        .with_text("{1}, Sacrifice another creature: The Ever-Changing 'Dane becomes a copy of the sacrificed creature, except it has this ability."),
    )
}
