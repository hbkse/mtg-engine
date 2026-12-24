use crate::ids::ETHERSWORN_SHIELDMAGE;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Ethersworn Shieldmage: Flash
// When this creature enters, prevent all damage that would be dealt to artifact creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHERSWORN_SHIELDMAGE,
        "Ethersworn Shieldmage",
        "{1}{W}{U}",
        &["Vedalken", "Wizard"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::grant_player_abilities(vec![Ability::Static(
            StaticAbility::Prevent {
                combat: None,
                // An artifact creature: both types, as two predicates.
                to: Some(
                    ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
                ),
                to_player: None,
                from: None,
                amount: PreventionAmount::All,
                then: None,
            },
        )]))
        .with_text("When this creature enters, prevent all damage that would be dealt to artifact creatures this turn."),
    )
}
