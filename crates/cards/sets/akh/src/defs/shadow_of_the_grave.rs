use crate::ids::SHADOW_OF_THE_GRAVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Shadow of the Grave: Return to your hand all cards in your graveyard that you cycled or discarded this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHADOW_OF_THE_GRAVE, "Shadow of the Grave", "{1}{B}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .events_this_turn(EventFilter::discarded(Who::You), EventRole::Object),
        )),
    )
}
