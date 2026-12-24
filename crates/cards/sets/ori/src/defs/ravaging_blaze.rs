use crate::helpers::*;
use crate::ids::RAVAGING_BLAZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ravaging Blaze: Ravaging Blaze deals X damage to target creature.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, Ravaging Blaze also deals X damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAVAGING_BLAZE, "Ravaging Blaze", "{X}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::X,
                },
            ),
        ]),
    )
}
