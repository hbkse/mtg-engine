use crate::ids::CRYOCLASM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cryoclasm: Destroy target Plains or Island. Cryoclasm deals 3 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRYOCLASM, "Cryoclasm", "{2}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .subtype("Plains")
                .subtype("Island"),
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
