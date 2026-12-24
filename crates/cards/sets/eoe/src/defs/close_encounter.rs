use crate::ids::CLOSE_ENCOUNTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Close Encounter: As an additional cost to cast this spell, choose a creature you control or a warped creature card you own in exile.
// Close Encounter deals damage equal to the power of the chosen creature or card to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLOSE_ENCOUNTER, "Close Encounter", "{1}{G}")
        // Rules 601.2b / 118.8.
        .with_ability(Ability::AdditionalCost(Cost::ChooseObject(
            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::creature().you_control(),
                ObjectFilter::card_in_exile()
                    .with_type(CardType::Creature)
                    .with(Predicate::Warped)
                    .you_own(),
            ]),
        )))
        .spell(
            vec![TargetSpec::creature()],
            // Rule 608.2h: its power as it is, or as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::ChosenForCost,
                    what: Quantity::Power,
                },
            },
        )
}
