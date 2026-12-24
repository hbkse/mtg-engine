use crate::helpers::*;
use crate::ids::DISRUPTING_SHOAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Disrupting Shoal: You may exile a blue card with mana value X from your hand rather than pay this spell's mana cost.
// Counter target spell if its mana value is X.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISRUPTING_SHOAL, "Disrupting Shoal", "{X}{U}{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(shoal_cost(Color::Blue))
        .spell(
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::when(
                // Rule 608.2h: checked as it resolves; any spell can be the target.
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::spell().mana_value_amount(Amount::X),
                },
                Effect::counter(0),
            ),
        )
}
