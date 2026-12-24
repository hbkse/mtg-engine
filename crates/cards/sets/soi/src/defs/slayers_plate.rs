use crate::helpers::*;
use crate::ids::SLAYERS_PLATE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Slayer's Plate: Equipped creature gets +4/+2.
// Whenever equipped creature dies, if it was a Human, create a 1/1 white Spirit creature token with flying.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SLAYERS_PLATE, "Slayer's Plate", "{3}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 2))
        .with_ability(
            // Rule 603.10a: judged as the creature last existed.
            Ability::triggered_if(
                Trigger::dies(ObjectFilter::attached()),
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::creature().subtype("Human"),
                },
                vec![],
                Effect::create_tokens(token("soi", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
            )
            .with_text("Whenever equipped creature dies, if it was a Human, create a 1/1 white Spirit creature token with flying."),
        )
}
