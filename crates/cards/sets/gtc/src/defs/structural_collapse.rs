use crate::ids::STRUCTURAL_COLLAPSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Structural Collapse: Target player sacrifices an artifact and a land of their choice. Structural Collapse deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRUCTURAL_COLLAPSE, "Structural Collapse", "{5}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Target(0),
                filter: ObjectFilter::permanent()
                    .any_of(vec![
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                        ObjectFilter::permanent().with_type(CardType::Land),
                    ])
                    .controlled_by_target(0),
                count: Amount::Fixed(2),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![Together::EachMatchesADifferent(vec![
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    ObjectFilter::permanent().with_type(CardType::Land),
                ])],
            }
            .named("chosen"),
            Effect::sacrifice_by(Objects::named("chosen"), PlayerRef::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Target(0)),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
