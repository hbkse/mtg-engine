use crate::helpers::*;
use crate::ids::WHIRLER_ROGUE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Whirler Rogue: When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying.
// Tap two untapped artifacts you control: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIRLER_ROGUE,
        "Whirler Rogue",
        "{2}{U}{U}",
        &["Human", "Rogue", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ori", token_ids::THOPTER_1_1_COLORLESS),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
                2,
            )],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("Tap two untapped artifacts you control: Target creature can't be blocked this turn."),
    )
}
