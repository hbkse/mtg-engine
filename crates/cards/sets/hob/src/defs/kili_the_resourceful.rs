use crate::ids::KILI_THE_RESOURCEFUL;
use mtg_engine_core::ability::{Ability, KeywordAbility, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Kíli the Resourceful: Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// As long as you have an enduring story, you may pay {0} rather than pay the equip cost of the first equip ability you activate each turn.
// Whenever another Dwarf or Equipment you control enters, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILI_THE_RESOURCEFUL,
        "Kíli the Resourceful",
        "{1}{W}",
        &["Dwarf", "Scout"],
        1,
        2,
    )
    .legendary()
    .with_ability(Ability::storied())
    .with_ability(Ability::as_long_as(
        Condition::YouHaveEnduringStory,
        StaticAbility::alternative_activation_cost(KeywordAbility::Equip, "{0}").first_each_turn(),
    ))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::enters(
                ObjectFilter::permanent()
                    .you_control()
                    .other()
                    .subtype("Dwarf")
                    .subtype("Equipment"),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever another Dwarf or Equipment you control enters, draw a card. This ability triggers only once each turn."),
    )
}
