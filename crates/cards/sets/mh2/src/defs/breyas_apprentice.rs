use crate::helpers::*;
use crate::ids::BREYAS_APPRENTICE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Breya's Apprentice: When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
// {T}, Sacrifice an artifact: Choose one —
// • Exile the top card of your library. Until the end of your next turn, you may play that card.
// • Target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREYAS_APPRENTICE,
        "Breya's Apprentice",
        "{2}{R}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mh2", token_ids::THOPTER_1_1_COLORLESS),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![],
                    may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
                ),
                SpellMode::new(vec![TargetSpec::creature()], Effect::pump(0, 2, 0)),
            ],
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::SacrificeMatching(artifact())],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{T}, Sacrifice an artifact: Choose one —"),
    )
}
