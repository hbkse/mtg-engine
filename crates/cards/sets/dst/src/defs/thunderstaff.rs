use crate::helpers::*;
use crate::ids::THUNDERSTAFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::PreventionAmount;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Thunderstaff: As long as this artifact is untapped, if a creature would deal combat damage to you, prevent 1 of that damage.
// {2}, {T}: Attacking creatures get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THUNDERSTAFF, "Thunderstaff", "{3}")
        .with_ability(self_static(
            this_is_untapped(),
            StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: Some(Who::You),
                from: Some(ObjectFilter::creature()),
                amount: PreventionAmount::N(Amount::Fixed(1)),
                then: None,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                pump_all(
                    ObjectFilter::creature().with(Predicate::Attacking),
                    Amount::Fixed(1),
                ),
            )
            .with_text("{2}, {T}: Attacking creatures get +1/+0 until end of turn."),
        )
}
