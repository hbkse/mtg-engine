use crate::helpers::*;
use crate::ids::EBON_DRAKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Ebon Drake: Flying
// Whenever a player casts a spell, you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EBON_DRAKE, "Ebon Drake", "{2}{B}", &["Drake"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell()),
                vec![],
                lose(1, PlayerRef::Controller),
            )
            .with_text("Whenever a player casts a spell, you lose 1 life."),
        )
}
