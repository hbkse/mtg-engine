use crate::ids::BIOMANCERS_FAMILIAR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Biomancer's Familiar: Activated abilities of creatures you control cost {2} less to activate. This effect can't reduce the mana in that cost to less than one mana.
// {T}: The next time target creature adapts this turn, it adapts as though it had no +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIOMANCERS_FAMILIAR,
        "Biomancer's Familiar",
        "{G}{U}",
        &["Mutant"],
        2,
        2,
    )
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_reduction(
            ObjectFilter::creature().you_control(),
            Amount::Fixed(2),
        )
        .leaving_at_least(1),
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::next_adapt_ignores_counters(Objects::Target(0)),
        )
        .with_text("{T}: The next time target creature adapts this turn, it adapts as though it had no +1/+1 counters on it."),
    )
}
