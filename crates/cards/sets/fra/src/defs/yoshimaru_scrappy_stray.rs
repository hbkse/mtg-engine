use crate::helpers::*;
use crate::ids::YOSHIMARU_SCRAPPY_STRAY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yoshimaru, Scrappy Stray: When Yoshimaru enters, another target creature you control fights up to one target creature an opponent controls. (Each deals damage equal to its power to the other.)
// {6}: Put a +1/+1 counter on target nonlegendary creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOSHIMARU_SCRAPPY_STRAY,
        "Yoshimaru, Scrappy Stray",
        "{1}{G}",
        &["Dog"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::creature().you_control().other(),
                TargetSpec::creature().opponent_controls().optional(),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_text("When Yoshimaru enters, another target creature you control fights up to one target creature an opponent controls."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{6}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_supertype(Supertype::Legendary),
            )],
            plus_one(Objects::Target(0), 1),
        )
        .with_text("{6}: Put a +1/+1 counter on target nonlegendary creature."),
    )
}
