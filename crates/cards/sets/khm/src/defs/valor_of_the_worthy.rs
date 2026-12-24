use crate::helpers::*;
use crate::ids::VALOR_OF_THE_WORTHY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Valor of the Worthy: Enchant creature
// Enchanted creature gets +1/+1.
// When enchanted creature leaves the battlefield, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VALOR_OF_THE_WORTHY,
        "Valor of the Worthy",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        // Rule 603.10a: looks back in time.
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached()),
            vec![],
            Effect::create_tokens(token("khm", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("When enchanted creature leaves the battlefield, create a 1/1 white Spirit creature token with flying."),
    )
}
