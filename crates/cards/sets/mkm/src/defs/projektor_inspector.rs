use crate::helpers::may_draw_then_discard;
use crate::ids::PROJEKTOR_INSPECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Projektor Inspector: Whenever this creature or another Detective you control enters and whenever a Detective you control is turned face up, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    let detective = || ObjectFilter::permanent().subtype("Detective").you_control();
    CardDefinition::creature(PROJEKTOR_INSPECTOR, "Projektor Inspector", "{2}{U}", &["Human", "Detective"], 3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::enters(detective().other()),
                    Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(detective())),
                ]),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever this creature or another Detective you control enters and whenever a Detective you control is turned face up, you may draw a card. If you do, discard a card."),
        )
}
