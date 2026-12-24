use crate::ids::CHAMBERED_NAUTILUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Chambered Nautilus: Whenever this creature becomes blocked, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMBERED_NAUTILUS,
        "Chambered Nautilus",
        "{2}{U}",
        &["Nautilus", "Beast"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature becomes blocked, you may draw a card."),
    )
}
