use crate::ids::JINXED_IDOL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jinxed Idol: At the beginning of your upkeep, this artifact deals 2 damage to you.
// Sacrifice a creature: Target opponent gains control of this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JINXED_IDOL, "Jinxed Idol", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("At the beginning of your upkeep, this artifact deals 2 damage to you."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::creature().you_control(),
                )],
                vec![TargetSpec::opponent()],
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                },
            )
            .with_text("Sacrifice a creature: Target opponent gains control of this artifact."),
        )
}
