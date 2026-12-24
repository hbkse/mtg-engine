use crate::helpers::*;
use crate::ids::KISHLA_VILLAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::ObjectFilter;

// Kishla Village: This land enters tapped unless you control an Island or a Swamp.
// {T}: Add {G}.
// {3}{G}, {T}: Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::land(KISHLA_VILLAGE, "Kishla Village")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Island").subtype("Swamp"),
        )))
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(
            Ability::activated(vec![mana("{3}{G}"), Cost::Tap], vec![], Effect::surveil(2))
                .with_text("{3}{G}, {T}: Surveil 2."),
        )
}
