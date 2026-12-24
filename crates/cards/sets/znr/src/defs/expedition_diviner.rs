use crate::helpers::*;
use crate::ids::EXPEDITION_DIVINER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Expedition Diviner: Flying
// As long as you control another Wizard, this creature has "When this creature dies, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPEDITION_DIVINER,
        "Expedition Diviner",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::permanent().subtype("Wizard").other()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(
                Ability::when_dies(Effect::draw(1))
                    .with_text("When this creature dies, draw a card."),
            ),
        },
    ))
}
