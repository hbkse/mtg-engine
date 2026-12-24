use crate::helpers::*;
use crate::ids::LEGION_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Legion Guildmage: {5}{R}, {T}: This creature deals 3 damage to each opponent.
// {2}{W}, {T}: Tap another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGION_GUILDMAGE,
        "Legion Guildmage",
        "{R}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{R}"), Cost::Tap],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("{5}{R}, {T}: This creature deals 3 damage to each opponent."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::creature().other()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}{W}, {T}: Tap another target creature."),
    )
}
