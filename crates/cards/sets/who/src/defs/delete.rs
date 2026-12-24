use crate::ids::DELETE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Delete: Delete deals X damage to each nonartifact creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DELETE, "Delete", "{X}{R}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().not_type(CardType::Artifact)),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::X,
        },
    )
}
