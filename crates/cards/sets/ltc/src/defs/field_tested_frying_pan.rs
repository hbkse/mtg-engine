use crate::helpers::*;
use crate::ids::FIELD_TESTED_FRYING_PAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Field-Tested Frying Pan: When this Equipment enters, create a Food token, then create a 1/1 white Halfling creature token and attach this Equipment to it.
// Equipped creature has "Whenever you gain life, this creature gets +X/+X until end of turn, where X is the amount of life you gained."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FIELD_TESTED_FRYING_PAN, "Field-Tested Frying Pan", "{2}{W}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("ltc", token_ids::FOOD), 1),
                Effect::create_tokens(token("ltc", token_ids::HALFLING), 1).named("created"),
                // If more than one was created, one of them (ruling).
                Effect::ChooseOneOf(Objects::named("created")).named("holder"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("holder"),
                },
            ]))
            .with_text("When this Equipment enters, create a Food token, then create a 1/1 white Halfling creature token and attach this Equipment to it."),
        )
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::EventAmount,
                    toughness: Amount::EventAmount,
                },
            )
            .with_text("Whenever you gain life, this creature gets +X/+X until end of turn, where X is the amount of life you gained."),
        ))
}
