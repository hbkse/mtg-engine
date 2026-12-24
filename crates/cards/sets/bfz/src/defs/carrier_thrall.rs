use crate::helpers::*;
use crate::ids::CARRIER_THRALL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Carrier Thrall: When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRIER_THRALL, "Carrier Thrall", "{1}{B}", &["Vampire"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
        )
}
