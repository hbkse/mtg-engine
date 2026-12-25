use crate::helpers::*;
use crate::ids::DOCTOR_STRANGE_MASTER_OF_MAGIC;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Doctor Strange, Master of Magic: Flying, vigilance, prowess
// {T}: Draw a card. Activate only if you've cast a noncreature spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCTOR_STRANGE_MASTER_OF_MAGIC,
        "Doctor Strange, Master of Magic",
        "{2}{W}{U}",
        &["Human", "Sorcerer", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                noncreature_spell(),
            ))),
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::draw(1))
        })
        .with_text("{T}: Draw a card. Activate only if you've cast a noncreature spell this turn."),
    )
}
