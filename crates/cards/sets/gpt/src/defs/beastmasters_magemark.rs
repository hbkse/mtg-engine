use crate::helpers::*;
use crate::ids::BEASTMASTERS_MAGEMARK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Beastmaster's Magemark: Enchant creature
// Creatures you control that are enchanted get +1/+1.
// Whenever a creature you control that's enchanted becomes blocked, it gets +1/+1 until end of turn for each creature blocking it.
pub fn card() -> CardDefinition {
    let enchanted = || ObjectFilter::creature().you_control().enchanted(true);
    CardDefinition::aura(
        BEASTMASTERS_MAGEMARK,
        "Beastmaster's Magemark",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(enchanted(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: enchanted(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: count(
                    ObjectFilter::creature().blocking(
                        ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                    ),
                ),
                toughness: count(
                    ObjectFilter::creature().blocking(
                        ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                    ),
                ),
            },
        )
        .with_text("Whenever a creature you control that's enchanted becomes blocked, it gets +1/+1 until end of turn for each creature blocking it."),
    )
}
