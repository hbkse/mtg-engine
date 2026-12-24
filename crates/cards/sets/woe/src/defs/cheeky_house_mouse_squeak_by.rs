use crate::ids::CHEEKY_HOUSE_MOUSE_SQUEAK_BY;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cheeky House-Mouse: (no rules text)
// // Squeak By: Target creature you control gets +1/+1 until end of turn. It can't be blocked by creatures with power 3 or greater this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHEEKY_HOUSE_MOUSE_SQUEAK_BY,
        "Cheeky House-Mouse",
        "{W}",
        &["Mouse"],
        2,
        1,
    )
    .with_adventure(
        CardDefinition::sorcery(CHEEKY_HOUSE_MOUSE_SQUEAK_BY, "Squeak By", "{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::seq(vec![
                    Effect::pump(0, 1, 1),
                    // Rule 509.1b: a blocking restriction.
                    Effect::restrict(
                        Objects::Target(0),
                        Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
                    ),
                ]),
            ),
    )
}
