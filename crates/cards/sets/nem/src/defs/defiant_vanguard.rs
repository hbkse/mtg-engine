use crate::helpers::*;
use crate::ids::DEFIANT_VANGUARD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Defiant Vanguard: When this creature blocks, at end of combat, destroy it and all creatures it blocked this turn.
// {5}, {T}: Search your library for a Rebel permanent card with mana value 4 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFIANT_VANGUARD,
        "Defiant Vanguard",
        "{2}{W}",
        &["Human", "Rebel"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::delayed(
                DelayedAt::EndOfCombat,
                // Rule 608.2f: all destroyed at once.
                Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().blocked_by_this_turn(ObjectFilter::attached_self()),
                ]))),
            ),
        )
        .with_text("When this creature blocks, at end of combat, destroy it and all creatures it blocked this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library)
                    .subtype("Rebel")
                    .max_mana_value(4),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{5}, {T}: Search your library for a Rebel permanent card with mana value 4 or less, put it onto the battlefield, then shuffle."),
    )
}
