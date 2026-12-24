use crate::helpers::*;
use crate::ids::ROADSIDE_RELIQUARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Roadside Reliquary: {T}: Add {C}.
// {2}, {T}, Sacrifice this land: Draw a card if you control an artifact. Draw a card if you control an enchantment.
pub fn card() -> CardDefinition {
    // The conditions are judged as it resolves; the land is already gone
    // but isn't an artifact or enchantment anyway.
    let draw_if = |t: CardType| {
        Effect::when(
            you_control_one(ObjectFilter::permanent().with_type(t).you_control()),
            Effect::draw(1),
        )
    };
    CardDefinition::land(ROADSIDE_RELIQUARY, "Roadside Reliquary")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    draw_if(CardType::Artifact),
                    draw_if(CardType::Enchantment),
                ]),
            )
            .with_text("{2}, {T}, Sacrifice this land: Draw a card if you control an artifact. Draw a card if you control an enchantment."),
        )
}
