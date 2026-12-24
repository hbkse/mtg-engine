use crate::helpers::*;
use crate::ids::MICHELANGELO_MUTANT_BFF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Michelangelo, Mutant BFF: Each creature you control with a counter on it can't be blocked by more than one creature.
// Whenever Michelangelo enters or attacks, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MICHELANGELO_MUTANT_BFF,
        "Michelangelo, Mutant BFF",
        "{2}{G}{G}",
        &["Mutant", "Ninja", "Turtle"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().with_any_counter(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
        )
        .with_text("Whenever Michelangelo enters or attacks, create a Mutagen token."),
    )
}
