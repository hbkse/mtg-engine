use crate::helpers::*;
use crate::ids::RELIC_OF_SAURON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Relic of Sauron: {T}: Add two mana in any combination of {U}, {B}, and/or {R}.
// {3}, {T}: Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RELIC_OF_SAURON, "Relic of Sauron", "{4}")
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::any_combination_of(
                Amount::Fixed(2),
                vec![ManaType::Blue, ManaType::Black, ManaType::Red],
            )),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::seq(vec![Effect::draw(2), discard(1)]),
            )
            .with_text("{3}, {T}: Draw two cards, then discard a card."),
        )
}
