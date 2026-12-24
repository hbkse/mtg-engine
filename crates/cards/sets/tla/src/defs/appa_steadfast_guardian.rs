use crate::helpers::*;
use crate::ids::APPA_STEADFAST_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Appa, Steadfast Guardian: Flash
// Flying
// When Appa enters, airbend any number of other target nonland permanents you control. (Exile them. While each one is exiled, its owner may cast it for {2} rather than its mana cost.)
// Whenever you cast a spell from exile, create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APPA_STEADFAST_GUARDIAN,
        "Appa, Steadfast Guardian",
        "{2}{W}{W}",
        &["Bison", "Ally"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))
                    .you_control()
                    .other()
                    .any_number(),
            ],
            Effect::airbend(Objects::EachTarget),
        )
        .with_text("When Appa enters, airbend any number of other target nonland permanents you control. (Exile them. While each one is exiled, its owner may cast it for {2} rather than its mana cost.)"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::cast(Who::You, ObjectFilter::spell()).from(FilterZone::Exile),
            ),
            vec![],
            create_ally(1),
        )
        .with_text("Whenever you cast a spell from exile, create a 1/1 white Ally creature token."),
    )
}
