use crate::ids::SUNSCAPE_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunscape Battlemage: Kicker {1}{G} and/or {2}{U} (You may pay an additional {1}{G} and/or {2}{U} as you cast this spell.)
// When this creature enters, if it was kicked with its {1}{G} kicker, destroy target creature with flying.
// When this creature enters, if it was kicked with its {2}{U} kicker, draw two cards.
// Rule 702.33f: each "kicked with its [A] kicker" ability is linked to that kicker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNSCAPE_BATTLEMAGE, "Sunscape Battlemage", "{2}{W}", &["Human", "Wizard"], 2, 2)
        .with_ability(Ability::kicker("{1}{G}"))
        .with_ability(Ability::kicker("{2}{U}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::KickedWith(0),
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, if it was kicked with its {1}{G} kicker, destroy target creature with flying."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::KickedWith(1),
                vec![],
                Effect::draw(2),
            )
            .with_text("When this creature enters, if it was kicked with its {2}{U} kicker, draw two cards."),
        )
}
