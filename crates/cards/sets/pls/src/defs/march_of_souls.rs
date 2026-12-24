use crate::helpers::*;
use crate::ids::MARCH_OF_SOULS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// March of Souls: Destroy all creatures. They can't be regenerated. For each creature destroyed this way, its controller creates a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARCH_OF_SOULS, "March of Souls", "{4}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature())),
            // Rule 701.8a: destroyed, wherever it went; its controller as it
            // was destroyed.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("pls", token_ids::SPIRIT_1_1_WHITE_FLYING),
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
