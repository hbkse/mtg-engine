use crate::ids::PEAK_ERUPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Peak Eruption: Destroy target Mountain. Peak Eruption deals 3 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEAK_ERUPTION, "Peak Eruption", "{2}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Mountain"),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(3),
            },
        ]),
    )
}
