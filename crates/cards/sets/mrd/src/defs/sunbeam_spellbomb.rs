use crate::helpers::*;
use crate::ids::SUNBEAM_SPELLBOMB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sunbeam Spellbomb: {W}, Sacrifice this artifact: You gain 5 life.
// {1}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUNBEAM_SPELLBOMB, "Sunbeam Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::SacrificeThis],
                vec![],
                Effect::gain_life(5),
            )
            .with_text("{W}, Sacrifice this artifact: You gain 5 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, Sacrifice this artifact: Draw a card."),
        )
}
