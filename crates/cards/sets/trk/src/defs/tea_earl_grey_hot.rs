use crate::helpers::*;
use crate::ids::TEA_EARL_GREY_HOT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tea, Earl Grey, Hot: When this artifact enters, draw a card.
// {2}, {T}, Sacrifice this artifact: Choose one —
// • This artifact deals 2 damage to target opponent.
// • You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TEA_EARL_GREY_HOT, "Tea, Earl Grey, Hot", "{2}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    SpellMode::new(vec![TargetSpec::opponent()], Effect::damage(2, 0)),
                    SpellMode::new(vec![], Effect::gain_life(3)),
                ],
                ..ActivatedAbility::new(
                    vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                    vec![],
                    Effect::seq(vec![]),
                )
            })
            .with_text("{2}, {T}, Sacrifice this artifact: Choose one —"),
        )
}
