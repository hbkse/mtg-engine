use crate::helpers::*;
use crate::ids::KATARA_SEEKING_REVENGE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Katara, Seeking Revenge: As an additional cost to cast this spell, you may waterbend {2}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// When Katara enters, draw a card, then discard a card unless her additional cost was paid.
// Katara gets +1/+1 for each Lesson card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATARA_SEEKING_REVENGE,
        "Katara, Seeking Revenge",
        "{3}{U/B}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::OptionalAdditionalCost(Cost::waterbend("{2}")))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::when(
                    Condition::Not(Box::new(Condition::AdditionalCostPaid)),
                    discard(1),
                ),
            ]),
        )
        .with_text("When Katara enters, draw a card, then discard a card unless her additional cost was paid."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(lessons_in_graveyard()),
        toughness: count(lessons_in_graveyard()),
    }))
}
