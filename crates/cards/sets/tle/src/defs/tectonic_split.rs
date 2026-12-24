use crate::helpers::*;
use crate::ids::TECTONIC_SPLIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Tectonic Split: As an additional cost to cast this spell, sacrifice half the lands you control, rounded up.
// Hexproof
// Lands you control have "{T}: Add three mana of any one color."
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::enchantment(TECTONIC_SPLIT, "Tectonic Split", "{4}{G}{G}")
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_permanents(
            lands(),
            Amount::Half {
                of: Box::new(count(lands())),
                round_up: true,
            },
            vec![],
        )))
        .with_keywords(&[Keyword::Hexproof])
        .with_ability(have(
            lands(),
            mana_ability(
                vec![Cost::Tap],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 3,
                }),
            ),
        ))
}
