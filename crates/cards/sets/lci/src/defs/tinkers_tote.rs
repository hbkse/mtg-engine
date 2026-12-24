use crate::helpers::*;
use crate::ids::TINKERS_TOTE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tinker's Tote: When this artifact enters, create two 1/1 colorless Gnome artifact creature tokens.
// {W}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TINKERS_TOTE, "Tinker's Tote", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("lci", token_ids::GNOME), 2))
                .with_text("When this artifact enters, create two 1/1 colorless Gnome artifact creature tokens."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::SacrificeThis],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{W}, Sacrifice this artifact: You gain 3 life."),
        )
}
