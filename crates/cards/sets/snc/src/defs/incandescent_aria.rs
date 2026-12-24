use crate::ids::INCANDESCENT_ARIA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Incandescent Aria: Incandescent Aria deals 3 damage to each nontoken creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCANDESCENT_ARIA, "Incandescent Aria", "{R}{G}{W}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().token(false)),
            amount: Amount::Fixed(3),
        },
    )
}
