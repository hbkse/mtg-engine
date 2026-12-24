use crate::helpers::*;
use crate::ids::DESCENT_OF_THE_DRAGONS;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::*;

// Descent of the Dragons: Destroy any number of target creatures. For each creature destroyed this way, its controller creates a 4/4 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DESCENT_OF_THE_DRAGONS,
        "Descent of the Dragons",
        "{4}{R}{R}",
    )
    .spell(
        vec![TargetSpec::creature().any_number()],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            // Rule 701.8a: destroyed, wherever it went; its controller as it
            // was destroyed.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("dtk", token_ids::DRAGON_4_4_RED_FLYING),
                    Amount::CountEvents {
                        event: EventFilter::new(EventKind::Destroyed)
                            .object(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .with_type(CardType::Creature),
                            )
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                )),
            },
        ]),
    )
}
