use crate::helpers::*;
use crate::ids::AGNA_QELA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::ObjectFilter;

// Agna Qel'a: This land enters tapped unless you control a basic land.
// {T}: Add {U}.
// {2}{U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(AGNA_QELA, "Agna Qel'a")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .with_type(Land)
                .supertype(Basic)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(
            Ability::activated(vec![mana("{2}{U}"), Cost::Tap], vec![], loot())
                .with_text("{2}{U}, {T}: Draw a card, then discard a card."),
        )
}
