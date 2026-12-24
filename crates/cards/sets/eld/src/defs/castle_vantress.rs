use crate::helpers::*;
use crate::ids::CASTLE_VANTRESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::ObjectFilter;

// Castle Vantress: This land enters tapped unless you control an Island.
// {T}: Add {U}.
// {2}{U}{U}, {T}: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::land(CASTLE_VANTRESS, "Castle Vantress")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Island"),
        )))
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(
            Ability::activated(vec![mana("{2}{U}{U}"), Cost::Tap], vec![], Effect::scry(2))
                .with_text("{2}{U}{U}, {T}: Scry 2."),
        )
}
