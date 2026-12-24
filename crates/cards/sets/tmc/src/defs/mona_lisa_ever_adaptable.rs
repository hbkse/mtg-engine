use crate::helpers::*;
use crate::ids::MONA_LISA_EVER_ADAPTABLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mona Lisa, Ever Adaptable: Whenever a player casts a creature spell, you create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONA_LISA_EVER_ADAPTABLE,
        "Mona Lisa, Ever Adaptable",
        "{3}{G}",
        &["Lizard", "Mutant"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            Effect::create_tokens(token("tmc", token_ids::MUTAGEN), 1),
        )
        .with_text("Whenever a player casts a creature spell, you create a Mutagen token."),
    )
}
