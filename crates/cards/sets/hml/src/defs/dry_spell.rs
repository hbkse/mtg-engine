use crate::ids::DRY_SPELL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dry Spell: Dry Spell deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRY_SPELL, "Dry Spell", "{1}{B}").spell(
        vec![],
        // Rule 120.4d: one instruction, all at once.
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature()),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::Fixed(1),
        },
    )
}
