use crate::helpers::*;
use crate::ids::RAVENOUS_ROBOTS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ravenous Robots: Whenever you cast an artifact spell, create a 1/1 colorless Robot artifact creature token.
// {R}, {T}: Creature tokens you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_ROBOTS,
        "Ravenous Robots",
        "{1}{R}",
        &["Robot"],
        2,
        1,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(Artifact)),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::ROBOT_1_1_COLORLESS_ARTIFACT), 1),
        )
        .with_text("Whenever you cast an artifact spell, create a 1/1 colorless Robot artifact creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().token(true)),
                Keyword::Haste,
            ),
        )
        .with_text("{R}, {T}: Creature tokens you control gain haste until end of turn."),
    )
}
