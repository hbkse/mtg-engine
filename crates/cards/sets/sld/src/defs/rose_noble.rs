use crate::helpers::*;
use crate::ids::ROSE_NOBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rose Noble: Ward {2}
// Whenever you cast a Doctor spell or creature spell with doctor's companion, draw a card.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROSE_NOBLE, "Rose Noble", "{3}{U}", &["Human"], 2, 3)
        .legendary()
        .with_keywords(&[Keyword::DoctorsCompanion])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Doctor"),
                    // Rule 702.124m.
                    ObjectFilter::spell().with_type(CardType::Creature).with_keyword(Keyword::DoctorsCompanion),
                ])),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast a Doctor spell or creature spell with doctor's companion, draw a card."),
        )
}
