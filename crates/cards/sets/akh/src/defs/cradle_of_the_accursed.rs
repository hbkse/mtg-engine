use crate::helpers::*;
use crate::ids::CRADLE_OF_THE_ACCURSED;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Cradle of the Accursed: {T}: Add {C}.
// {3}, {T}, Sacrifice this land: Create a 2/2 black Zombie creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRADLE_OF_THE_ACCURSED, "Cradle of the Accursed").with_subtypes(&["Desert"])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::create_tokens(token("akh", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("{3}, {T}, Sacrifice this land: Create a 2/2 black Zombie creature token. Activate only as a sorcery."),
    )
}
