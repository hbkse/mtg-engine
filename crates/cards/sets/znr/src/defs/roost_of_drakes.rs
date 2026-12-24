use crate::helpers::*;
use crate::ids::ROOST_OF_DRAKES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Roost of Drakes: Kicker {2}{U}
// When this enchantment enters, if it was kicked, create a 2/2 blue Drake creature token with flying.
// Whenever you cast a kicked spell, create a 2/2 blue Drake creature token with flying.
pub fn card() -> CardDefinition {
    let drake = || Effect::create_tokens(token("znr", token_ids::DRAKE_2_2_BLUE), 1);
    CardDefinition::enchantment(ROOST_OF_DRAKES, "Roost of Drakes", "{U}")
        .with_ability(Ability::kicker("{2}{U}"))
        .with_ability(
            Ability::triggered_if(Trigger::this_enters(), Condition::Kicked, vec![], drake())
                .with_text("When this enchantment enters, if it was kicked, create a 2/2 blue Drake creature token with flying."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
                vec![],
                drake(),
            )
            .with_text("Whenever you cast a kicked spell, create a 2/2 blue Drake creature token with flying."),
        )
}
