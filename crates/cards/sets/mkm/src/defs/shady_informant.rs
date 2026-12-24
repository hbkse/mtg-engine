use crate::ids::SHADY_INFORMANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shady Informant: When this creature dies, it deals 2 damage to any target.
// Disguise {2}{B/R}{B/R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADY_INFORMANT,
        "Shady Informant",
        "{3}{B}{R}",
        &["Ogre", "Rogue"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature dies, it deals 2 damage to any target."),
    )
    .with_ability(Ability::disguise("{2}{B/R}{B/R}"))
}
