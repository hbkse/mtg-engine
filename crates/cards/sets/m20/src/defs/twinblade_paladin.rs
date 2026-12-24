use crate::ids::TWINBLADE_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Twinblade Paladin: Whenever you gain life, put a +1/+1 counter on this creature. As long as you have 25 or more life, this creature has double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINBLADE_PALADIN,
        "Twinblade Paladin",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::LifeOf(PlayerRef::Controller),
            n: 25,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(DoubleStrike)),
        },
    ))
}
