use crate::helpers::*;
use crate::ids::ASHIOKS_ADEPT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ashiok's Adept: Heroic — Whenever you cast a spell that targets this creature, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASHIOKS_ADEPT, "Ashiok's Adept", "{2}{B}", &["Human", "Wizard"], 1, 3)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
                vec![],
                discard_for(1, PlayerRef::EachOpponent),
            )
            .with_text("Heroic — Whenever you cast a spell that targets this creature, each opponent discards a card."),
        )
}
