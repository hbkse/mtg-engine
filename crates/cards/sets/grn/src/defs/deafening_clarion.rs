use crate::helpers::*;
use crate::ids::DEAFENING_CLARION;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Deafening Clarion: Choose one or both —
// • Deafening Clarion deals 3 damage to each creature.
// • Creatures you control gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEAFENING_CLARION, "Deafening Clarion", "{1}{R}{W}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::creature()),
                        amount: Amount::Fixed(3),
                    },
                ),
                (
                    vec![],
                    Effect::gain_ability(
                        Objects::Matching(creatures_you_control()),
                        Ability::Keyword(Lifelink),
                    ),
                ),
            ],
        )
        .choosing_at_least(1)
}
