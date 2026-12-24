use crate::ids::ROLLING_EARTHQUAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rolling Earthquake: Rolling Earthquake deals X damage to each creature without horsemanship and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROLLING_EARTHQUAKE, "Rolling Earthquake", "{X}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Horsemanship)),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::X,
        },
    )
}
