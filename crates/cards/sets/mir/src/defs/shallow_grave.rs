use crate::helpers::*;
use crate::ids::SHALLOW_GRAVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shallow Grave: Return the top creature card of your graveyard to the battlefield. That creature gains haste until end of turn. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHALLOW_GRAVE, "Shallow Grave", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::top_creature_card_of_your_graveyard(),
            ))
            .named("entered"),
            Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
            at_next_end_step(Effect::exile(Objects::named("entered"))),
        ]),
    )
}
