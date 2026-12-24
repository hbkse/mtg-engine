use crate::helpers::*;
use crate::ids::KAVARON_MEMORIAL_WORLD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// Kavaron, Memorial World: This land enters tapped.
// {T}: Add {R}.
// Station (Tap another creature you control: Put charge counters equal to its power on this Planet. Station only as a sorcery.)
// 12+ | {1}{R}, {T}, Sacrifice a land: Create a 2/2 colorless Robot artifact creature token, then creatures you control get +1/+0 and gain haste until end of turn.
pub fn card() -> CardDefinition {
    planet(
        KAVARON_MEMORIAL_WORLD,
        "Kavaron, Memorial World",
        Red,
        vec![Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("eoe", token_ids::ROBOT_2_2_COLORLESS), 1),
                pump_team(1, 0),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
            ]),
        )
        .with_text("{1}{R}, {T}, Sacrifice a land: Create a 2/2 colorless Robot artifact creature token, then creatures you control get +1/+0 and gain haste until end of turn.")],
    )
}
