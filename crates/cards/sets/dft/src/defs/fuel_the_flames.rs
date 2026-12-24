use crate::ids::FUEL_THE_FLAMES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fuel the Flames: Fuel the Flames deals 2 damage to each creature.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FUEL_THE_FLAMES, "Fuel the Flames", "{2}{R}")
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(2),
            },
        )
        .with_ability(Ability::cycling("{2}"))
}
