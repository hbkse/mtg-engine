use crate::helpers::*;
use crate::ids::GARGOYLE_CASTLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;

// Gargoyle Castle: {T}: Add {C}.
// {5}, {T}, Sacrifice this land: Create a 3/4 colorless Gargoyle artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::land(GARGOYLE_CASTLE, "Gargoyle Castle")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("m10", token_ids::GARGOYLE), 1),
            )
            .with_text("{5}, {T}, Sacrifice this land: Create a 3/4 colorless Gargoyle artifact creature token with flying."),
        )
}
