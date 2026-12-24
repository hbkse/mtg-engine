use crate::ids::ASHES_TO_ASHES;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashes to Ashes: Exile two target nonartifact creatures. Ashes to Ashes deals 5 damage to you.
pub fn card() -> CardDefinition {
    // One word "target" for both (rule 115.3): two different creatures.
    let nonartifact_creature = || TargetSpec::object(ObjectFilter::creature().not_type(Artifact));
    CardDefinition::sorcery(ASHES_TO_ASHES, "Ashes to Ashes", "{1}{B}{B}").spell(
        vec![nonartifact_creature(), nonartifact_creature()],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(5),
            },
        ]),
    )
}
