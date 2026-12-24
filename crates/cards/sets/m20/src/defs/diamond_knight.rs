use crate::helpers::*;
use crate::ids::DIAMOND_KNIGHT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Diamond Knight: Vigilance (Attacking doesn't cause this creature to tap.)
// As this creature enters, choose a color.
// Whenever you cast a spell of the chosen color, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIAMOND_KNIGHT, "Diamond Knight", "{3}", &["Knight"], 1, 1)
        .also_type(Artifact)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().chosen_color()),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text(
                "Whenever you cast a spell of the chosen color, put a +1/+1 counter on this creature.",
            ),
        )
}
