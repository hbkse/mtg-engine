use crate::ids::ROOTWATER_MATRIARCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rootwater Matriarch: {T}: Gain control of target creature for as long as that creature is enchanted.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTWATER_MATRIARCH,
        "Rootwater Matriarch",
        "{2}{U}{U}",
        &["Merfolk"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            // Rule 611.2b: over once it's no longer enchanted.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().enchanted(true),
                },
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    // `ForAsLongAs` replaces the "until end of turn"
                    // duration with its own.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text(
            "{T}: Gain control of target creature for as long as that creature is enchanted.",
        ),
    )
}
