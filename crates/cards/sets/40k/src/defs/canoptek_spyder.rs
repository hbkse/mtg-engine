use crate::ids::CANOPTEK_SPYDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Canoptek Spyder: Flying
// Fabricator Claw Array — Whenever another nontoken artifact creature or Vehicle you control enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANOPTEK_SPYDER, "Canoptek Spyder", "{5}", &["Spider"], 4, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .you_control()
                        .other()
                        .token(false)
                        .any_of(vec![
                            ObjectFilter::creature()
                                .with(Predicate::Type(vec![CardType::Artifact])),
                            ObjectFilter::permanent().subtype("Vehicle"),
                        ]),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Fabricator Claw Array — Whenever another nontoken artifact creature or Vehicle you control enters, draw a card."),
        )
}
