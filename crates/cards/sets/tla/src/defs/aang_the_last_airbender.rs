use crate::ids::AANG_THE_LAST_AIRBENDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aang, the Last Airbender: Flying
// When Aang enters, airbend up to one other target nonland permanent. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
// Whenever you cast a Lesson spell, Aang gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AANG_THE_LAST_AIRBENDER,
        "Aang, the Last Airbender",
        "{3}{W}",
        &["Human", "Avatar", "Ally"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))
                    .other()
                    .optional(),
            ],
            Effect::airbend(Objects::Target(0)),
        )
        .with_text("When Aang enters, airbend up to one other target nonland permanent. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Lesson")),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("Whenever you cast a Lesson spell, Aang gains lifelink until end of turn."),
    )
}
