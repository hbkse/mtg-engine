use crate::ids::EZZAROOT_CHANNELER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;
// Ezzaroot Channeler: Reach
// Creature spells you cast cost {X} less to cast, where X is the amount of life you gained this turn.
// {T}: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZZAROOT_CHANNELER,
        "Ezzaroot Channeler",
        "{5}{G}",
        &["Treefolk", "Druid"],
        4,
        6,
    )
    .with_keywords(&[Keyword::Reach])
    // Rule 118.7a: only generic mana.
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        amount: Amount::life_gained_this_turn(),
    }))
    .with_ability(
        Ability::activated(
            vec![mtg_engine_core::ability::Cost::Tap],
            vec![],
            Effect::gain_life(2),
        )
        .with_text("{T}: You gain 2 life."),
    )
}
