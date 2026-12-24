use crate::helpers::*;
use crate::ids::TERRARION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Terrarion: This artifact enters tapped.
// {2}, {T}, Sacrifice this artifact: Add two mana in any combination of colors.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TERRARION, "Terrarion", "{1}")
        .with_ability(Ability::enters_tapped())
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::any_combination(Amount::Fixed(2))),
        ))
        .with_ability(
            Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1)).with_text(
                "When this artifact is put into a graveyard from the battlefield, draw a card.",
            ),
        )
}
