use crate::helpers::*;
use crate::ids::WIZARDS_ROCKETS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};

// Wizard's Rockets: This artifact enters tapped.
// {X}, {T}, Sacrifice this artifact: Add X mana in any combination of colors.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WIZARDS_ROCKETS, "Wizard's Rockets", "{1}")
        .with_ability(Ability::enters_tapped())
        .with_ability(mana_ability(
            vec![mana("{X}"), Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::any_combination(Amount::X)),
        ))
        .with_ability(
            Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1)).with_text(
                "When this artifact is put into a graveyard from the battlefield, draw a card.",
            ),
        )
}
