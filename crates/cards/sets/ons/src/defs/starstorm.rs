use crate::ids::STARSTORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Starstorm: Starstorm deals X damage to each creature.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STARSTORM, "Starstorm", "{X}{R}{R}")
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::X,
            },
        )
        .with_ability(Ability::cycling("{3}"))
}
