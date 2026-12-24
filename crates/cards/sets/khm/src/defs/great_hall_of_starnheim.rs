use crate::helpers::*;
use crate::ids::GREAT_HALL_OF_STARNHEIM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Black;

// Great Hall of Starnheim: This land enters tapped.
// {T}: Add {B}.
// {W}{W}{B}, {T}, Sacrifice this land and a creature you control: Create a 4/4 white Angel Warrior creature token with flying and vigilance. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(GREAT_HALL_OF_STARNHEIM, "Great Hall of Starnheim")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{W}{W}{B}"),
                    Cost::Tap,
                    Cost::SacrificeThis,
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![],
                Effect::create_tokens(
                    token("khm", token_ids::ANGEL_WARRIOR_4_4_WHITE_FLYING_VIGILANCE),
                    1,
                ),
            )
            .with_text("{W}{W}{B}, {T}, Sacrifice this land and a creature you control: Create a 4/4 white Angel Warrior creature token with flying and vigilance. Activate only as a sorcery."),
        )
}
