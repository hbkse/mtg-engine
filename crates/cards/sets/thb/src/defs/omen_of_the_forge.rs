use crate::helpers::*;
use crate::ids::OMEN_OF_THE_FORGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Omen of the Forge: Flash
// When this enchantment enters, it deals 2 damage to any target.
// {2}{R}, Sacrifice this enchantment: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMEN_OF_THE_FORGE, "Omen of the Forge", "{1}{R}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("When this enchantment enters, it deals 2 damage to any target."),
        )
        .with_ability(omen_scry("{2}{R}"))
}
