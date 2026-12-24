use crate::helpers::*;
use crate::ids::FAERIE_SLUMBER_PARTY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Faerie Slumber Party: Return all creatures to their owners' hands. For each opponent who controlled a creature returned this way, you create two 1/1 blue Faerie creature tokens with flying and "This token can block only creatures with flying."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FAERIE_SLUMBER_PARTY, "Faerie Slumber Party", "{4}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().for_any_player())),
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::when(
                    Condition::Happened {
                        // Rule 110.2: the creature was controlled by that
                        // opponent as it was returned.
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Battlefield)
                            .to(FilterZone::Hand)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
                            .object(ObjectFilter::creature().for_any_player()),
                        window: Window::ThisResolution,
                    },
                    Effect::create_tokens(
                        token("woe", token_ids::FAERIE_1_1_BLUE_FLYING_THIS_CREATURE_CAN),
                        2,
                    ),
                )),
            },
        ]),
    )
}
