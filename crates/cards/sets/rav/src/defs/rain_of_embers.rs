use crate::ids::RAIN_OF_EMBERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rain of Embers: Rain of Embers deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAIN_OF_EMBERS, "Rain of Embers", "{1}{R}").spell(
        vec![],
        // Rule 120.3: all at once.
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Each(ObjectFilter::creature()), Amount::Fixed(1)),
                (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(1)),
            ],
        ),
    )
}
