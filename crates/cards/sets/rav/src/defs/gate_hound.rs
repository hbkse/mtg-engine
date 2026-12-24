use crate::helpers::*;
use crate::ids::GATE_HOUND;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Gate Hound: Creatures you control have vigilance as long as this creature is enchanted.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GATE_HOUND, "Gate Hound", "{2}{W}", &["Dog"], 1, 1).with_ability(
        self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().enchanted(true),
            },
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
            },
        ),
    )
}
