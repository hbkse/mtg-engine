use crate::helpers::*;
use crate::ids::ARMED_DANGEROUS;
use mtg_engine_core::ability::{Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Armed // Dangerous
// Armed ({1}{R}, Sorcery): Target creature gets +1/+1 and gains double strike until end of turn.
// Dangerous ({3}{G}, Sorcery): All creatures able to block target creature this turn do so.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = ARMED_DANGEROUS;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Armed", "{1}{R}").spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 1, 1, Keyword::DoubleStrike),
        ),
        CardDefinition::sorcery(id, "Dangerous", "{3}{G}")
            .spell(
                vec![TargetSpec::creature()],
                // Rule 509.1c: a requirement for every creature able to block it.
                Effect::restrict(Objects::Target(0), Restriction::AllAbleToBlockDoSo),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
