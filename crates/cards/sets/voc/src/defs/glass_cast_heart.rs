use crate::helpers::*;
use crate::ids::GLASS_CAST_HEART;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Glass-Cast Heart: Whenever one or more Vampires you control attack, create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// {B}, {T}, Pay 1 life: Create a 1/1 white and black Vampire creature token with lifelink.
// {B}{B}, {T}, Sacrifice this artifact and thirteen Blood tokens: Each opponent loses 13 life and you gain 13 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLASS_CAST_HEART, "Glass-Cast Heart", "{2}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::attack_with(Who::You, ObjectFilter::creature().subtype("Vampire"), 1),
                vec![],
                create_blood(Amount::Fixed(1)),
            )
            .with_text("Whenever one or more Vampires you control attack, create a Blood token. (It's an artifact with \"{1}, {T}, Discard a card, Sacrifice this token: Draw a card.\")"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{B}"), Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::create_tokens(token("voc", token_ids::VAMPIRE_1_1_WHITE_BLACK), 1),
            )
            .with_text("{B}, {T}, Pay 1 life: Create a 1/1 white and black Vampire creature token with lifelink."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{B}{B}"),
                    Cost::Tap,
                    Cost::SacrificeThis,
                    Cost::sacrifice_permanents(blood_tokens_you_control(), 13, vec![]),
                ],
                vec![],
                drain(13),
            )
            .with_text("{B}{B}, {T}, Sacrifice this artifact and thirteen Blood tokens: Each opponent loses 13 life and you gain 13 life."),
        )
}
