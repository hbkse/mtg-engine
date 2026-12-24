use crate::helpers::*;
use crate::ids::PATAGIA_VIPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Patagia Viper: Flying
// When this creature enters, create two 1/1 green and blue Snake creature tokens.
// When this creature enters, sacrifice it unless {U} was spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PATAGIA_VIPER, "Patagia Viper", "{3}{G}", &["Snake"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("c15", token_ids::SNAKE_1_1_BLUE_GREEN),
                2,
            ))
            .with_text(
                "When this creature enters, create two 1/1 green and blue Snake creature tokens.",
            ),
        )
        .with_ability(
            Ability::when_enters(Effect::when(
                Condition::Not(Box::new(spent(ManaType::Blue))),
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            ))
            .with_text("When this creature enters, sacrifice it unless {U} was spent to cast it."),
        )
}
