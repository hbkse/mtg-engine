use crate::helpers::*;
use crate::ids::TOCASIAS_DIG_SITE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Tocasia's Dig Site: {T}: Add {C}.
// {3}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::land(TOCASIAS_DIG_SITE, "Tocasia's Dig Site")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(vec![mana("{3}"), Cost::Tap], vec![], Effect::surveil(1))
                .with_text("{3}, {T}: Surveil 1."),
        )
}
