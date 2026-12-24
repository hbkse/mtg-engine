use crate::ids::EARTHQUAKE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Earthquake: Earthquake deals X damage to each creature without flying and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EARTHQUAKE, "Earthquake", "{X}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().without_keyword(Flying)),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::X,
        },
    )
}
