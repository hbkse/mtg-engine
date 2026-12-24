use crate::helpers::*;
use crate::ids::BLOODBRAID_MARAUDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bloodbraid Marauder: This creature can't block.
// Delirium — This spell has cascade as long as there are four or more card types among cards in your graveyard. (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODBRAID_MARAUDER,
        "Bloodbraid Marauder",
        "{1}{R}",
        &["Human", "Berserker"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(cascade_with_delirium())
}

/// Cascade (rule 702.85a) that the spell has only with delirium. Cascade is
/// nothing but "when you cast this spell", so it has it or not at the moment
/// it becomes cast (601.2i, ruling), never as the ability resolves: part of
/// the trigger event (603.2), not an intervening "if" (603.4).
fn cascade_with_delirium() -> Ability {
    let Ability::Triggered(mut cascade) = Ability::cascade() else {
        unreachable!("cascade is a triggered ability (702.85a)");
    };
    cascade.trigger = Trigger::While {
        trigger: Box::new(cascade.trigger),
        condition: delirium(),
    };
    Ability::Triggered(cascade).with_text("Delirium — This spell has cascade as long as there are four or more card types among cards in your graveyard. (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)")
}
