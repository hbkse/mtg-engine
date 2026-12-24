use crate::helpers::*;
use crate::ids::FRACTURING_GUST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::*;

// Fracturing Gust: Destroy all artifacts and enchantments. You gain 2 life for each permanent destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRACTURING_GUST, "Fracturing Gust", "{2}{G/W}{G/W}{G/W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(artifact_or_enchantment())),
            // Rule 701.8a: only those actually destroyed (not regenerated
            // or indestructible).
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(Amount::CountEvents {
                        event: EventFilter::new(EventKind::Destroyed).object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .any_type(&[CardType::Artifact, CardType::Enchantment]),
                        ),
                        window: Window::ThisResolution,
                    }),
                    2,
                ),
            },
        ]),
    )
}
