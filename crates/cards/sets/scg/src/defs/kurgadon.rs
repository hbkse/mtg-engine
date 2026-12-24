use crate::ids::KURGADON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kurgadon: Whenever you cast a creature spell with mana value 6 or greater, put three +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KURGADON, "Kurgadon", "{4}{G}", &["Beast"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .min_mana_value(6),
            ),
            vec![],
            Effect::plus_one_counters_on_self(3),
        )
        .with_text("Whenever you cast a creature spell with mana value 6 or greater, put three +1/+1 counters on this creature."),
    )
}
