use crate::helpers::*;
use crate::ids::BIG_APPLE_3_A_M;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Big Apple, 3 a.m.: This land enters tapped. As it enters, choose a color.
// {T}: Add one mana of the chosen color.
// {5}, {T}: Create a 1/1 black Rat creature token for each opponent you have.
pub fn card() -> CardDefinition {
    CardDefinition::land(BIG_APPLE_3_A_M, "Big Apple, 3 a.m.")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChosenColor { count: 1.into() },
        )))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                // "For each opponent you have": one, with two players.
                Effect::create_tokens(token("tmt", token_ids::RAT_1_1_BLACK), 1),
            )
            .with_text(
                "{5}, {T}: Create a 1/1 black Rat creature token for each opponent you have.",
            ),
        )
}
