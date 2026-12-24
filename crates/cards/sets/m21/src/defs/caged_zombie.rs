use crate::helpers::*;
use crate::ids::CAGED_ZOMBIE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};

// Caged Zombie: {1}{B}, {T}: Each opponent loses 2 life. Activate only if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAGED_ZOMBIE, "Caged Zombie", "{2}{B}", &["Zombie"], 2, 3).with_ability(
        {
            let Ability::Activated(mut a) = Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap],
                vec![],
                lose(2, PlayerRef::EachOpponent),
            ) else {
                unreachable!()
            };
            a.condition = Some(Condition::creature_died_this_turn());
            Ability::Activated(a).with_text(
                "{1}{B}, {T}: Each opponent loses 2 life. Activate only if a creature died this turn.",
            )
        },
    )
}
