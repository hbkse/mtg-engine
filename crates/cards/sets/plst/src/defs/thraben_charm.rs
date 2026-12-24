use crate::helpers::*;
use crate::ids::THRABEN_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thraben Charm: Choose one —
// • Thraben Charm deals damage equal to twice the number of creatures you control to target creature.
// • Destroy target enchantment.
// • Exile any number of target players' graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THRABEN_CHARM, "Thraben Charm", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Scaled(Box::new(count(creatures_you_control())), 2),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::player().any_number()],
            // At once (603.2c); a player not targeted matches nothing.
            Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard().any_of(
                vec![
                    ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    ObjectFilter::card_in_graveyard().controlled_by_target(1),
                ],
            ))),
        ),
    ])
}
