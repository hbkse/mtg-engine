use crate::ids::SIEGE_SMASH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Siege Smash: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Choose one —
// • Destroy target artifact.
// • Target creature gets +3/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIEGE_SMASH, "Siege Smash", "{1}{R}")
        .with_keywords(&[Keyword::SplitSecond])
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 3, 2),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            ),
        ])
}
