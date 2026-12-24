use crate::helpers::*;
use crate::ids::RENDING_VINES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Rending Vines: Destroy target artifact or enchantment if its mana value is less than or equal to the number of cards in your hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RENDING_VINES, "Rending Vines", "{1}{G}{G}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::seq(vec![
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent()
                            .max_mana_value_amount(cards_in_your_hand()),
                    },
                    Effect::Destroy(Objects::Target(0)),
                ),
                Effect::draw(1),
            ]),
        )
}
