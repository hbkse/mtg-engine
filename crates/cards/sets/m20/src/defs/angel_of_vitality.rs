use crate::ids::ANGEL_OF_VITALITY;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Angel of Vitality: Flying. If you would gain life, you gain that much life plus 1 instead. This creature gets +2/+2 as long as you have 25 or more life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_VITALITY,
        "Angel of Vitality",
        "{2}{W}",
        &["Angel"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::life_gained(Who::You),
        instead: Instead::plus(1),
    }))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::LifeOf(PlayerRef::Controller),
            n: 25,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
