use crate::helpers::*;
use crate::ids::GATES_OF_ISTFELL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::White;

// Gates of Istfell: This land enters tapped.
// {T}: Add {W}.
// {2}{W}{U}{U}, {T}, Sacrifice this land: You gain 2 life and draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::land(GATES_OF_ISTFELL, "Gates of Istfell")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{U}{U}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::draw(2)]),
            )
            .with_text(
                "{2}{W}{U}{U}, {T}, Sacrifice this land: You gain 2 life and draw two cards.",
            ),
        )
}
