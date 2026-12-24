use crate::helpers::*;
use crate::ids::HALO_FOUNTAIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

/// "{mana}, {T}, Untap N tapped creatures you control" (rules 602.2b,
/// 701.26b).
fn costs(mana_cost: &str, count: usize) -> Vec<Cost> {
    vec![
        mana(mana_cost),
        Cost::Tap,
        Cost::UntapMatching {
            filter: ObjectFilter::creature().you_control(),
            count,
        },
    ]
}

// Halo Fountain: {W}, {T}, Untap a tapped creature you control: Create a 1/1 green and white Citizen creature token.
// {W}{W}, {T}, Untap two tapped creatures you control: Draw a card.
// {W}{W}{W}{W}{W}, {T}, Untap fifteen tapped creatures you control: You win the game.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HALO_FOUNTAIN, "Halo Fountain", "{2}{W}")
        .with_ability(
            Ability::activated(
                costs("{W}", 1),
                vec![],
                Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1),
            )
            .with_text("{W}, {T}, Untap a tapped creature you control: Create a 1/1 green and white Citizen creature token."),
        )
        .with_ability(
            Ability::activated(costs("{W}{W}", 2), vec![], Effect::draw(1))
                .with_text("{W}{W}, {T}, Untap two tapped creatures you control: Draw a card."),
        )
        .with_ability(
            // Rule 104.2b: you win the game: each opponent loses it.
            Ability::activated(
                costs("{W}{W}{W}{W}{W}", 15),
                vec![],
                Effect::win_the_game(),
            )
            .with_text("{W}{W}{W}{W}{W}, {T}, Untap fifteen tapped creatures you control: You win the game."),
        )
}
