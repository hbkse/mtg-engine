use crate::ids::ESSENCE_LEAK;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Essence Leak: Enchant permanent
// As long as enchanted permanent is red or green, it has "At the beginning of your upkeep, sacrifice this permanent unless you pay its mana cost."
pub fn card() -> CardDefinition {
    CardDefinition::aura(ESSENCE_LEAK, "Essence Leak", "{U}", ObjectFilter::permanent()).with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached().color(Color::Red).color(Color::Green),
            ability: Box::new(
                Ability::triggered(
                    Trigger::your_upkeep(),
                    vec![],
                    // Rule 118.6: one with no mana cost can't be paid for.
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::ManaCostOf {
                            of: Objects::This,
                            reduced_by: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                    },
                )
                .with_text("At the beginning of your upkeep, sacrifice this permanent unless you pay its mana cost."),
            ),
        }),
    )
}
