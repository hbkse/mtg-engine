use crate::helpers::*;
use crate::ids::JINXED_RING;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jinxed Ring: Whenever a nontoken permanent is put into your graveyard from the battlefield, this artifact deals 1 damage to you.
// Sacrifice a creature: Target opponent gains control of this artifact. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JINXED_RING, "Jinxed Ring", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().token(false).you_own()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a nontoken permanent is put into your graveyard from the battlefield, this artifact deals 1 damage to you."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(creatures_you_control())],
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
