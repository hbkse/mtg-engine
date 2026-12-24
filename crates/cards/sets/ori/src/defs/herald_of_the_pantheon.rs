use crate::ids::HERALD_OF_THE_PANTHEON;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Herald of the Pantheon: Enchantment spells you cast cost {1} less to cast.
// Whenever you cast an enchantment spell, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_THE_PANTHEON,
        "Herald of the Pantheon",
        "{1}{G}",
        &["Centaur", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(Enchantment),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(Enchantment)),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever you cast an enchantment spell, you gain 1 life."),
    )
}
