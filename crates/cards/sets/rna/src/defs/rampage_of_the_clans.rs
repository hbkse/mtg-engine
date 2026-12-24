use crate::helpers::*;
use crate::ids::RAMPAGE_OF_THE_CLANS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rampage of the Clans: Destroy all artifacts and enchantments. For each permanent destroyed this way, its controller creates a 3/3 green Centaur creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAMPAGE_OF_THE_CLANS, "Rampage of the Clans", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(artifact_or_enchantment())),
            // Rule 701.8a: destroyed, wherever it went; its controller as it
            // was destroyed.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("rna", token_ids::CENTAUR_3_3_GREEN),
                    Amount::CountEvents {
                        event: EventFilter::new(EventKind::Destroyed)
                            .object(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .any_type(&[CardType::Artifact, CardType::Enchantment]),
                            )
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                )),
            },
        ]),
    )
}
