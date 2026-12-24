use crate::helpers::*;
use crate::ids::KAERVEKS_SPITE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaervek's Spite: As an additional cost to cast this spell, sacrifice all permanents you control and discard your hand.
// Target player loses 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KAERVEKS_SPITE, "Kaervek's Spite", "{B}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeAll(
            ObjectFilter::permanent().you_control(),
        )))
        .with_ability(Ability::AdditionalCost(Cost::DiscardHand))
        .spell(vec![TargetSpec::player()], lose(5, PlayerRef::Target(0)))
}
