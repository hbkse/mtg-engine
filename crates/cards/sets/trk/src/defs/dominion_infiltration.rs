use crate::helpers::*;
use crate::ids::DOMINION_INFILTRATION;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dominion Infiltration: Choose X target creatures your opponents control. For each of them, create a token that's a copy of that creature, except it has changeling. Those tokens gain haste. Exile those tokens at the beginning of the next end step. (They're every creature type.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DOMINION_INFILTRATION,
        "Dominion Infiltration",
        "{X}{R}{R}{R}",
    )
    .spell(
        vec![TargetSpec::object(opponents_creature()).exactly(Amount::X)],
        Effect::seq(vec![
            token_copy(
                Objects::EachTarget,
                CopyExceptions {
                    add_abilities: vec![Ability::Keyword(Keyword::Changeling)],
                    ..Default::default()
                },
            )
            .named("created"),
            gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
            // Rule 603.7c: the tokens created here.
            at_next_end_step(Effect::exile(Objects::named("created"))),
        ]),
    )
}
