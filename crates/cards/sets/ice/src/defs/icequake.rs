use crate::helpers::ice_age::snow_land;
use crate::ids::ICEQUAKE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icequake: Destroy target land. If that land was a snow land, Icequake deals 1 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ICEQUAKE, "Icequake", "{1}{B}{B}").spell(
        // Rule 608.2h: the land as it was destroyed.
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: snow_land(),
            },
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(1),
                },
            ]),
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
