use crate::helpers::*;
use crate::ids::FOUL_FAMILIAR;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Foul Familiar: This creature can't block.
// {B}, Pay 1 life: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOUL_FAMILIAR, "Foul Familiar", "{2}{B}", &["Spirit"], 3, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{B}"), Cost::PayLife(1)],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{B}, Pay 1 life: Return this creature to its owner's hand."),
        )
}
