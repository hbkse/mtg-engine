use crate::helpers::*;
use crate::ids::FOUNDRY_OF_THE_CONSULS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;

// Foundry of the Consuls: {T}: Add {C}.
// {5}, {T}, Sacrifice this land: Create two 1/1 colorless Thopter artifact creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::land(FOUNDRY_OF_THE_CONSULS, "Foundry of the Consuls")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("ori", token_ids::THOPTER_1_1_COLORLESS), 2),
            )
            .with_text("{5}, {T}, Sacrifice this land: Create two 1/1 colorless Thopter artifact creature tokens with flying."),
        )
}
