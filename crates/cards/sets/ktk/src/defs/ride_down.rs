use crate::ids::RIDE_DOWN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ride Down: Destroy target blocking creature. Creatures that were blocked by that creature this combat gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIDE_DOWN, "Ride Down", "{R}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 509.1h: blocked by it this combat, judged after it's gone.
            Effect::gain_keyword(
                Objects::Matching(
                    ObjectFilter::creature()
                        .blocked_by(ObjectFilter::creature().with(Predicate::IsTarget(0))),
                ),
                Keyword::Trample,
            ),
        ]),
    )
}
