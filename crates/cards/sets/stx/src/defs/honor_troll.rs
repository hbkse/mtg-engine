use crate::ids::HONOR_TROLL;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Honor Troll: Vigilance
// If you would gain life, you gain that much life plus 1 instead.
// This creature gets +2/+1 as long as you have 25 or more life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HONOR_TROLL,
        "Honor Troll",
        "{2}{G}",
        &["Troll", "Druid"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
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
            toughness: Amount::Fixed(1),
        },
    ))
}
