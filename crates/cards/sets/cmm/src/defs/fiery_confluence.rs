use crate::ids::FIERY_CONFLUENCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fiery Confluence: Choose three. You may choose the same mode more than once.
// • Fiery Confluence deals 1 damage to each creature.
// • Fiery Confluence deals 2 damage to each opponent.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIERY_CONFLUENCE, "Fiery Confluence", "{2}{R}{R}").modal_choose(
        3,
        true,
        vec![
            (
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(1),
                },
            ),
            (
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(2),
                },
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ],
    )
}
