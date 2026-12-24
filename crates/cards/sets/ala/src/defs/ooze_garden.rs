use crate::helpers::*;
use crate::ids::OOZE_GARDEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ooze Garden: {1}{G}, Sacrifice a non-Ooze creature: Create an X/X green Ooze creature token, where X is the sacrificed creature's power. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OOZE_GARDEN, "Ooze Garden", "{1}{G}").with_ability(
        Ability::activated(
            vec![
                mana("{1}{G}"),
                Cost::SacrificeMatching(
                    ObjectFilter::creature().not_subtype("Ooze").you_control(),
                ),
            ],
            vec![],
            Effect::sized_tokens(
                token("ala", token_ids::OOZE_X_X_GREEN),
                Amount::Fixed(1),
                // Rule 608.2h: its power as it last existed.
                Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            ),
        )
        .activate_only_as_sorcery()
        .with_text("{1}{G}, Sacrifice a non-Ooze creature: Create an X/X green Ooze creature token, where X is the sacrificed creature's power. Activate only as a sorcery."),
    )
}
