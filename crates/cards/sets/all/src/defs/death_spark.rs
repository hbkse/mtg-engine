use crate::helpers::ice_age::{creature_card_directly_above, may_pay};
use crate::ids::DEATH_SPARK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Death Spark: Death Spark deals 1 damage to any target.
// At the beginning of your upkeep, if this card is in your graveyard with a creature card directly above it, you may pay {1}. If you do, return this card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATH_SPARK,"Death Spark","{R}")
.spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
.with_ability(Ability::triggered_from_graveyard(Trigger::your_upkeep(), Some(creature_card_directly_above()), vec![], may_pay("{1}", Effect::ReturnToHand(Objects::This))).with_text("At the beginning of your upkeep, if this card is in your graveyard with a creature card directly above it, you may pay {1}. If you do, return this card to your hand."))
}
