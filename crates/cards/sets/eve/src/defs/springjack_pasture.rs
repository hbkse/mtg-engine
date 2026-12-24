use crate::helpers::*;
use crate::ids::SPRINGJACK_PASTURE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Springjack Pasture: {T}: Add {C}.
// {4}, {T}: Create a 0/1 white Goat creature token.
// {T}, Sacrifice X Goats: Add X mana of any one color. You gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::land(SPRINGJACK_PASTURE, "Springjack Pasture")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("eve", token_ids::GOAT), 1),
            )
            .with_text("{4}, {T}: Create a 0/1 white Goat creature token."),
        )
        // Rule 605.1a: a mana ability, life gain included.
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                // Rule 109.2: any Goat permanent.
                Cost::SacrificeX(ObjectFilter::permanent().subtype("Goat").you_control()),
            ],
            Effect::seq(vec![
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: all_colors(),
                    count: Amount::X,
                }),
                Effect::GainLife {
                    player: mtg_engine_core::effect::PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        ))
}
