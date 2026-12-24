use crate::ids::AFTERSHOCK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aftershock: Destroy target artifact, creature, or land. Aftershock deals 3 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AFTERSHOCK, "Aftershock", "{2}{R}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Land,
        ]))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(3),
            },
        ]),
    )
}
