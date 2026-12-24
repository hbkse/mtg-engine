use crate::helpers::*;
use crate::ids::PATRICIANS_SCORN;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Patrician's Scorn: If you've cast another white spell this turn, you may cast this spell without paying its mana cost.
// Destroy all enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PATRICIANS_SCORN, "Patrician's Scorn", "{3}{W}")
        // Rule 118.9: "another": never this spell itself.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::Happened {
                event: EventFilter::cast(
                    Who::You,
                    ObjectFilter::spell().color(Color::White).other(),
                ),
                window: Window::ThisTurn,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )),
        )
}
