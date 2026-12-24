use crate::ids::DRELNOCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Drelnoch: Whenever this creature becomes blocked, you may draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRELNOCH, "Drelnoch", "{4}{U}", &["Yeti", "Mutant"], 3, 3)
        .with_ability(
            Ability::triggered(
                // Rule 509.3d: once, however many creatures block it.
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(2)),
                },
            )
            .with_text("Whenever this creature becomes blocked, you may draw two cards."),
        )
}
