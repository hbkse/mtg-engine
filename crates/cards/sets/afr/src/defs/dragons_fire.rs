use crate::ids::DRAGONS_FIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dragon's Fire: As an additional cost to cast this spell, you may reveal a Dragon card from your hand or choose a Dragon you control.
// Dragon's Fire deals 3 damage to target creature or planeswalker. If you revealed a Dragon card or chose a Dragon as you cast this spell, Dragon's Fire deals damage equal to the power of that card or creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAGONS_FIRE, "Dragon's Fire", "{1}{R}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            count: 1,
            exile: false,
        }))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::if_else(
                Condition::AdditionalCostPaid,
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::ChosenForCost,
                        what: Quantity::Power,
                    },
                },
                Effect::damage(3, 0),
            ),
        )
}
