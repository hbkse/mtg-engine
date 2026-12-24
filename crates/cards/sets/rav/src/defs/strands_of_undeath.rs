use crate::helpers::*;
use crate::ids::STRANDS_OF_UNDEATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strands of Undeath: Enchant creature
// When this Aura enters, target player discards two cards.
// {B}: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STRANDS_OF_UNDEATH,
        "Strands of Undeath",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .with_text("When this Aura enters, target player discards two cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{B}: Regenerate enchanted creature."),
    )
}
