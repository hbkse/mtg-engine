use crate::ids::SWELTERING_SUNS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sweltering Suns: Sweltering Suns deals 3 damage to each creature.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWELTERING_SUNS, "Sweltering Suns", "{1}{R}{R}")
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(3),
            },
        )
        .with_ability(Ability::cycling("{3}"))
}
