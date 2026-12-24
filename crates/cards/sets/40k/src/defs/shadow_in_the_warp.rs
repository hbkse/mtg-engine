use crate::helpers::*;
use crate::ids::SHADOW_IN_THE_WARP;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shadow in the Warp: The first creature spell you cast each turn costs {2} less to cast.
// Whenever an opponent casts their first noncreature spell each turn, this enchantment deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHADOW_IN_THE_WARP, "Shadow in the Warp", "{1}{R}{G}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().nth_among_spells_this_turn(1, ObjectFilter::spell().with_type(CardType::Creature)),
            amount: 2,
            per: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::Opponent, noncreature_spell(), 1),
                vec![],
                Effect::damage(2, DamageTo::Players(PlayerRef::Triggering)),
            )
            .with_text("Whenever an opponent casts their first noncreature spell each turn, this enchantment deals 2 damage to that player."),
        )
}
