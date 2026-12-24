use crate::helpers::*;
use crate::ids::BAT_COLONY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bat Colony: When this enchantment enters, create a 1/1 black Bat creature token with flying for each mana from a Cave spent to cast it.
// Whenever a Cave you control enters, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BAT_COLONY, "Bat Colony", "{2}{W}")
        // Rule 601.2h: mana from a Cave spent to cast it.
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("lci", token_ids::BAT_1_1_BLACK),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaFromSourcesSpentToCast(
                        ObjectFilter::permanent().subtype("Cave"),
                    ),
                },
            ))
            .with_text("When this enchantment enters, create a 1/1 black Bat creature token with flying for each mana from a Cave spent to cast it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Cave").you_control()),
                vec![TargetSpec::object(creatures_you_control())],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("Whenever a Cave you control enters, put a +1/+1 counter on target creature you control."),
        )
}
