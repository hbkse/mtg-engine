use crate::helpers::*;
use crate::ids::FOUNTAINPORT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Fountainport: {T}: Add {C}.
// {2}, {T}, Sacrifice a token: Draw a card.
// {3}, {T}, Pay 1 life: Create a 1/1 blue Fish creature token.
// {4}, {T}: Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::land(FOUNTAINPORT, "Fountainport")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::permanent().you_control().token(true)),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Sacrifice a token: Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::create_tokens(token("blb", token_ids::FISH_1_1_BLUE), 1),
            )
            .with_text("{3}, {T}, Pay 1 life: Create a 1/1 blue Fish creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("blb", token_ids::TREASURE), 1),
            )
            .with_text("{4}, {T}: Create a Treasure token."),
        )
}
