use crate::helpers::*;
use crate::ids::SPROUTBACK_TRUDGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
// Sproutback Trudge: This spell costs {X} less to cast, where X is the amount of life you gained this turn.
// Trample
// At the beginning of your end step, if you gained life this turn, you may cast this creature from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPROUTBACK_TRUDGE, "Sproutback Trudge", "{7}{G}{G}", &["Fungus", "Beast"], 9, 7)
        .with_ability(Ability::CostsLessBy(Amount::life_gained_this_turn()))
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            // Rule 113.6k: it works from the graveyard. Rule 608.2g: cast as
            // the ability resolves, its cost paid.
            Ability::triggered_from_graveyard(
                Trigger::your_end_step(),
                Some(gained_life_this_turn()),
                vec![],
                Effect::may_cast(
                    Objects::Matching(ObjectFilter::card_in_graveyard().this()),
                    false,
                ),
            )
            .with_text("At the beginning of your end step, if you gained life this turn, you may cast this creature from your graveyard."),
        )
}
