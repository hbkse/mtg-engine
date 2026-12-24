use crate::helpers::*;
use crate::ids::FEAST_OF_FLESH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Feast of Flesh: Feast of Flesh deals X damage to target creature and you gain X life, where X is 1 plus the number of cards named Feast of Flesh in all graveyards.
pub fn card() -> CardDefinition {
    // Counted as it resolves (this spell is still on the stack).
    let x = || {
        Amount::Plus(
            Box::new(count(
                ObjectFilter::card_in_graveyard().named("Feast of Flesh"),
            )),
            1,
        )
    };
    CardDefinition::sorcery(FEAST_OF_FLESH, "Feast of Flesh", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: x(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: x(),
            },
        ]),
    )
}
