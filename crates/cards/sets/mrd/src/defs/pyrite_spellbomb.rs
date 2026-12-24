use crate::helpers::*;
use crate::ids::PYRITE_SPELLBOMB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pyrite Spellbomb: {R}, Sacrifice this artifact: It deals 2 damage to any target.
// {1}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PYRITE_SPELLBOMB, "Pyrite Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{R}, Sacrifice this artifact: It deals 2 damage to any target."),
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
