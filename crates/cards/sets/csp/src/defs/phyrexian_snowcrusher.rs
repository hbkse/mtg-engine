use crate::helpers::*;
use crate::ids::PHYREXIAN_SNOWCRUSHER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Snowcrusher: This creature attacks each combat if able.
// {1}{S}: This creature gets +1/+0 until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_SNOWCRUSHER,
        "Phyrexian Snowcrusher",
        "{6}",
        &["Phyrexian", "Juggernaut"],
        6,
        5,
    )
    .also_type(CardType::Artifact)
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::activated(vec![mana("{1}{S}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{S}: This creature gets +1/+0 until end of turn."),
    )
}
