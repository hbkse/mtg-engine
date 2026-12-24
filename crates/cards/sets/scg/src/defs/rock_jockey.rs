use crate::helpers::*;
use crate::ids::ROCK_JOCKEY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Rock Jockey: You can't cast Rock Jockey if you've played a land this turn.
// You can't play lands if this creature was cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROCK_JOCKEY, "Rock Jockey", "{2}{R}", &["Goblin"], 3, 3)
        .with_ability(Ability::CastOnly(Condition::Not(Box::new(
            Condition::Happened {
                event: EventFilter::new(EventKind::LandPlayed).by(Who::You),
                window: Window::ThisTurn,
            },
        ))))
        .with_ability(self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent()
                    .was_cast()
                    .entered_zone_this_turn(),
            },
            StaticAbility::cant_play_lands(Who::You),
        ))
}
