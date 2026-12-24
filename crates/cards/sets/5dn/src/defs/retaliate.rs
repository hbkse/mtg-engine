use crate::ids::RETALIATE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::EventRole;
use mtg_engine_core::target::ObjectFilter;

// Retaliate: Destroy all creatures that dealt damage to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETALIATE, "Retaliate", "{2}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().events_this_turn(
                EventFilter::player_dealt_damage(Who::You, None),
                EventRole::Source,
            ),
        )),
    )
}
