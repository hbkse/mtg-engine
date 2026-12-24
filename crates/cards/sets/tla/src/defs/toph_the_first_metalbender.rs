use crate::helpers::*;
use crate::ids::TOPH_THE_FIRST_METALBENDER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Toph, the First Metalbender: Nontoken artifacts you control are lands in addition to their other types. (They don't gain the ability to {T} for mana.)
// At the beginning of your end step, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPH_THE_FIRST_METALBENDER,
        "Toph, the First Metalbender",
        "{1}{R}{G}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    // Rule 205.1b: a type added "in addition to" the object's other types;
    // no land subtype, so no mana ability (305.6).
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .token(false)
            .you_control(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Land],
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![land_you_control()],
            Effect::earthbend(0, 2),
        )
        .with_text("At the beginning of your end step, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)"),
    )
}
