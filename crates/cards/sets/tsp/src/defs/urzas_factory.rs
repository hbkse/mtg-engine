use crate::helpers::*;
use crate::ids::URZAS_FACTORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Urza's Factory: {T}: Add {C}.
// {7}, {T}: Create a 2/2 colorless Assembly-Worker artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(URZAS_FACTORY, "Urza's Factory")
        .with_subtypes(&["Urza's"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("tsp", token_ids::ASSEMBLY_WORKER), 1),
            )
            .with_text("{7}, {T}: Create a 2/2 colorless Assembly-Worker artifact creature token."),
        )
}
