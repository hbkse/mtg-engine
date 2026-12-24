use crate::helpers::*;
use crate::ids::ABUNDANT_MAW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::TargetSpec;

// Abundant Maw: Emerge {6}{B} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, target opponent loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABUNDANT_MAW,
        "Abundant Maw",
        "{8}",
        &["Eldrazi", "Leech"],
        6,
        4,
    )
    .with_ability(Ability::emerge("{6}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(3, PlayerRef::Target(0)), Effect::gain_life(3)]),
        )
        .with_text("When you cast this spell, target opponent loses 3 life and you gain 3 life."),
    )
}
