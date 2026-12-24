use crate::helpers::*;
use crate::ids::TAPESTRY_OF_THE_AGES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::event::{EventFilter, Window};

// Tapestry of the Ages: {2}, {T}: Draw a card. Activate only if you've cast a noncreature spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TAPESTRY_OF_THE_AGES, "Tapestry of the Ages", "{4}").with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Happened {
                event: EventFilter::cast(Who::You, noncreature_spell()),
                window: Window::ThisTurn,
            }),
            ..ActivatedAbility::new(vec![mana("{2}"), Cost::Tap], vec![], Effect::draw(1))
        })
        .with_text(
            "{2}, {T}: Draw a card. Activate only if you've cast a noncreature spell this turn.",
        ),
    )
}
