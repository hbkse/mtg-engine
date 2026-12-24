use crate::helpers::*;
use crate::ids::AVATAR_ROKU_FIREBENDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Avatar Roku, Firebender: Whenever a player attacks, add six {R}. Until end of combat, you don't lose this mana as steps end.
// {R}{R}{R}: Target creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_ROKU_FIREBENDER,
        "Avatar Roku, Firebender",
        "{3}{R}{R}{R}",
        &["Human", "Avatar"],
        6,
        6,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::Any, 1),
            vec![],
            Effect::UntilEndOfCombat(Box::new(Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Red; 6]),
                restriction: None,
                rider: None,
                persistent: true,
            })),
        )
        .with_text("Whenever a player attacks, add six {R}. Until end of combat, you don't lose this mana as steps end."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}{R}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 3, 0),
        )
        .with_text("{R}{R}{R}: Target creature gets +3/+0 until end of turn."),
    )
}
