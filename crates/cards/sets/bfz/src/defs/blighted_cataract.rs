use crate::helpers::*;
use crate::ids::BLIGHTED_CATARACT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// Blighted Cataract: {T}: Add {C}.
// {5}{U}, {T}, Sacrifice this land: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLIGHTED_CATARACT, "Blighted Cataract")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{5}{U}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{5}{U}, {T}, Sacrifice this land: Draw two cards."),
        )
}
