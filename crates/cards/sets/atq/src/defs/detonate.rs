use crate::ids::DETONATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Detonate: Destroy target artifact with mana value X. It can't be regenerated. Detonate deals X damage to that artifact's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DETONATE, "Detonate", "{X}{R}").spell(
        // Rules 601.2b / 601.2c: X is announced before the target is chosen.
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .mana_value_amount(Amount::X),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::X,
            },
        ]),
    )
}
