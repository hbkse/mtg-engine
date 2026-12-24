use crate::ids::STORMS_WRATH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Storm's Wrath: Storm's Wrath deals 4 damage to each creature and each planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STORMS_WRATH, "Storm's Wrath", "{2}{R}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_type(CardType::Planeswalker)),
            amount: Amount::Fixed(4),
        },
    )
}
