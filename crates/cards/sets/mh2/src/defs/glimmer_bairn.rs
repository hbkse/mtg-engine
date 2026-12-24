use crate::ids::GLIMMER_BAIRN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Glimmer Bairn: Sacrifice a token: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLIMMER_BAIRN, "Glimmer Bairn", "{G}", &["Ouphe"], 1, 2).with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().you_control().token(true),
            )],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Sacrifice a token: This creature gets +2/+2 until end of turn."),
    )
}
