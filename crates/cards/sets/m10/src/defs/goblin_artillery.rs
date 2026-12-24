use crate::ids::GOBLIN_ARTILLERY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Goblin Artillery: {T}: This creature deals 2 damage to any target and 3 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ARTILLERY,
        "Goblin Artillery",
        "{1}{R}{R}",
        &["Goblin", "Warrior"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(2)),
                    (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(3)),
                ],
            )]),
        )
        .with_text("{T}: This creature deals 2 damage to any target and 3 damage to you."),
    )
}
