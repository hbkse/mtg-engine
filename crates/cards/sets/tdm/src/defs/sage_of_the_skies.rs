use crate::ids::SAGE_OF_THE_SKIES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sage of the Skies: When you cast this spell, if you've cast another spell this turn, copy this spell. (The copy becomes a token.)
// Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_THE_SKIES,
        "Sage of the Skies",
        "{2}{W}",
        &["Human", "Monk"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast_this_spell(),
            // This spell counts too: another one means two or more.
            Condition::AmountAtLeast {
                amount: Amount::spells_cast_this_turn(ObjectFilter::spell()),
                n: 2,
            },
            vec![],
            Effect::copy_spell_same_targets(Objects::Triggering),
        )
        .with_text(
            "When you cast this spell, if you've cast another spell this turn, copy this spell.",
        ),
    )
}
