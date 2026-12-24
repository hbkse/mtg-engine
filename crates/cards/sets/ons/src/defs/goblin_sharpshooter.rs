use crate::helpers::*;
use crate::ids::GOBLIN_SHARPSHOOTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Sharpshooter: This creature doesn't untap during your untap step.
// Whenever a creature dies, untap this creature.
// {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SHARPSHOOTER,
        "Goblin Sharpshooter",
        "{2}{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(restricted(
        ObjectFilter::attached_self(),
        Restriction::DoesntUntap,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever a creature dies, untap this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
}
