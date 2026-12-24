use crate::helpers::*;
use crate::ids::SHADOW_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Shadow Guildmage: {U}, {T}: Put target creature you control on top of its owner's library.
// {R}, {T}: This creature deals 1 damage to any target and 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOW_GUILDMAGE,
        "Shadow Guildmage",
        "{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("{U}, {T}: Put target creature you control on top of its owner's library."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(1)),
                    (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(1)),
                ],
            ),
        )
        .with_text("{R}, {T}: This creature deals 1 damage to any target and 1 damage to you."),
    )
}
