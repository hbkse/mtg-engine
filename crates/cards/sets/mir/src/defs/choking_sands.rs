use crate::ids::CHOKING_SANDS;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Choking Sands: Destroy target non-Swamp land. If that land was nonbasic, Choking Sands deals 2 damage to the land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHOKING_SANDS, "Choking Sands", "{1}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_subtype("Swamp"),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().not_supertype(Supertype::Basic),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(2),
                },
            ),
        ]),
    )
}
