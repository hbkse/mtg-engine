use crate::ids::STEAM_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Steam Blast: Steam Blast deals 2 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STEAM_BLAST, "Steam Blast", "{2}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature()),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::Fixed(2),
        },
    )
}
