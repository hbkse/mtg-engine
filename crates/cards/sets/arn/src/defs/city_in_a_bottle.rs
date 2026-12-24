use crate::helpers::*;
use crate::ids::CITY_IN_A_BOTTLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// City in a Bottle: Whenever one or more other nontoken permanents with a name originally printed in the Arabian Nights expansion are on the battlefield, their controllers sacrifice them.
// Players can't cast spells or play lands with a name originally printed in the Arabian Nights expansion.
pub fn card() -> CardDefinition {
    let printed = |filter| expansions::originally_printed_in(filter, expansions::ARABIAN_NIGHTS);
    let others = || printed(ObjectFilter::permanent().other().token(false));
    CardDefinition::artifact(CITY_IN_A_BOTTLE, "City in a Bottle", "{2}")
        .with_ability(
            // Rule 603.8: a state trigger.
            Ability::triggered(
                Trigger::State(Condition::AmountAtLeast { amount: count(others()), n: 1 }),
                vec![],
                Effect::its_controller_sacrifices(Objects::Matching(others())),
            )
            .with_text("Whenever one or more other nontoken permanents with a name originally printed in the Arabian Nights expansion are on the battlefield, their controllers sacrifice them."),
        )
        .with_ability(Ability::Static(StaticAbility::CantBeCast { spells: printed(ObjectFilter::spell()) }))
        .with_ability(Ability::Static(StaticAbility::cant_play_lands_matching(
            Who::Any,
            printed(ObjectFilter::in_zone(FilterZone::Any)),
        )))
}
