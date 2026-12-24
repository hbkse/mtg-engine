use crate::helpers::*;
use crate::ids::JIANG_YANGGU_WILDCRAFTER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Jiang Yanggu, Wildcrafter: Each creature you control with a +1/+1 counter on it has "{T}: Add one mana of any color."
// −1: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JIANG_YANGGU_WILDCRAFTER,
        "Jiang Yanggu, Wildcrafter",
        "{2}{G}",
        "Yanggu",
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::tap_for_mana_of_choice(&ANY_COLOR)),
    }))
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("−1: Put a +1/+1 counter on target creature."),
    )
}
