use crate::helpers::*;
use crate::ids::WILD_UNRAVELING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wild Unraveling: As an additional cost to cast this spell, blight 2 or pay {1}. (To blight 2, put two -1/-1 counters on a creature you control.)
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILD_UNRAVELING, "Wild Unraveling", "{U}{U}")
        .with_ability(Ability::AdditionalCost(Cost::BlightOrPay {
            count: 2,
            mana: cost("{1}"),
        }))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
