use crate::helpers::*;
use crate::ids::SOUL_EXCHANGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Soul Exchange: As an additional cost to cast this spell, exile a creature you control.
// Return target creature card from your graveyard to the battlefield. Put a +2/+2 counter on that creature if the exiled creature was a Thrull.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_EXCHANGE, "Soul Exchange", "{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("returned"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::PermanentsPaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Thrull"),
                    },
                    put_counters(
                        Objects::named("returned"),
                        CounterKind::power_toughness(2, 2),
                        1,
                    ),
                ),
            ]),
        )
}
