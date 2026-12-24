use crate::helpers::*;
use crate::ids::KINDRED_BOON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kindred Boon: As this enchantment enters, choose a creature type.
// {1}{W}: Put a divinity counter on target creature you control of the chosen type.
// Each creature you control with a divinity counter on it has indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KINDRED_BOON, "Kindred Boon", "{2}{W}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![TargetSpec::object(creatures_you_control().chosen_type())],
                put_counters(Objects::Target(0), named("divinity"), 1),
            )
            .with_text(
                "{1}{W}: Put a divinity counter on target creature you control of the chosen type.",
            ),
        )
        .with_ability(Ability::grant(
            creatures_you_control().with(Predicate::Counter(named("divinity"))),
            Keyword::Indestructible,
        ))
}
