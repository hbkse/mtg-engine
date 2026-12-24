use crate::ids::POISON_THE_WELL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Poison the Well: Destroy target land. Poison the Well deals 2 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POISON_THE_WELL, "Poison the Well", "{2}{B/R}{B/R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Its controller as it last was (608.2h).
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
