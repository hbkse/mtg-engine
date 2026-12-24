use crate::ids::SEE_RED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// See Red: Enchant creature
// Enchanted creature gets +2/+1 and has first strike.
// At the beginning of your end step, if you didn't attack with a creature this turn, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SEE_RED, "See Red", "{1}{R}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::FirstStrike))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Not(Box::new(Condition::you_attacked_this_turn())),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of your end step, if you didn't attack with a creature this turn, sacrifice this Aura."),
        )
}
