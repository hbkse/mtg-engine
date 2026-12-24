use crate::ids::GALVANIC_ARC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Galvanic Arc: Enchant creature
// When this Aura enters, it deals 3 damage to any target.
// Enchanted creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GALVANIC_ARC,
        "Galvanic Arc",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("When this Aura enters, it deals 3 damage to any target."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
}
