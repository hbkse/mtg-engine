use crate::ids::GLYPH_OF_LIFE;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Glyph of Life: Choose target Wall creature. Whenever that creature is dealt damage by an attacking creature this turn, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLYPH_OF_LIFE, "Glyph of Life", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().subtype("Wall"))],
        Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .object(ObjectFilter::in_zone(FilterZone::Any).among(Objects::Target(0)))
                    .source(ObjectFilter::creature().attacking()),
            ))),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ),
    )
}
