use crate::helpers::*;
use crate::ids::BLISTERPOD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Blisterpod: Devoid (This card has no color.)
// When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLISTERPOD, "Blisterpod", "{G}", &["Eldrazi", "Drone"], 1, 1)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
        )
}
