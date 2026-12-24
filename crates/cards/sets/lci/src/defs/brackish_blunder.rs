use crate::helpers::*;
use crate::ids::BRACKISH_BLUNDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brackish Blunder: Return target creature to its owner's hand. If it was tapped, create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRACKISH_BLUNDER, "Brackish Blunder", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        // Judged before it returns: "if it was tapped".
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().tapped(true),
            },
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                create_maps(Amount::Fixed(1)),
            ]),
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
