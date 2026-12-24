use crate::helpers::*;
use crate::ids::ROMANA_II;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Romana II: Vigilance
// {1}, {T}: Create a tapped token that's a copy of target token that entered this turn.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROMANA_II,
        "Romana II",
        "{3}{W}",
        &["Time Lord", "Scientist"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .token(true)
                    .entered_zone_this_turn(),
            )],
            token_copy(Objects::Target(0), Default::default()).tapped(),
        )
        .with_text(
            "{1}, {T}: Create a tapped token that's a copy of target token that entered this turn.",
        ),
    )
    .with_keywords(&[Keyword::DoctorsCompanion])
}
