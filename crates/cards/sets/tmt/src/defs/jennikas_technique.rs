use crate::ids::JENNIKAS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jennika's Technique: Sneak {R} (You may cast this spell for {R} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Jennika's Technique deals 2 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JENNIKAS_TECHNIQUE, "Jennika's Technique", "{2}{R}")
        .with_ability(Ability::sneak("{R}"))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(2),
            },
        )
}
