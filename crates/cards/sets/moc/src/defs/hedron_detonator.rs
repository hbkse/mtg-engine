use crate::helpers::*;
use crate::ids::HEDRON_DETONATOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hedron Detonator: Whenever an artifact you control enters, this creature deals 1 damage to target opponent.
// {T}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEDRON_DETONATOR,
        "Hedron Detonator",
        "{2}{R}",
        &["Goblin", "Artificer"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever an artifact you control enters, this creature deals 1 damage to target opponent."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::sacrifice_permanents(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                    2,
                    vec![],
                ),
            ],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("{T}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this turn."),
    )
}
