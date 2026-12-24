use crate::ids::GLYPH_OF_DOOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Glyph of Doom: Choose target Wall creature. At this turn's next end of combat, destroy all creatures that were blocked by that creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLYPH_OF_DOOM, "Glyph of Doom", "{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().subtype("Wall"))],
        Effect::delayed(
            DelayedAt::EndOfCombat,
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().with(
                Predicate::BlockedByThisTurn(Box::new(
                    ObjectFilter::in_zone(FilterZone::Any).among(Objects::Target(0)),
                )),
            ))),
        )
        .this_turn(),
    )
}
