use crate::helpers::*;
use crate::ids::SUNSTRIKE_LEGIONNAIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sunstrike Legionnaire: This creature doesn't untap during your untap step.
// Whenever another creature enters, untap this creature.
// {T}: Tap target creature with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSTRIKE_LEGIONNAIRE,
        "Sunstrike Legionnaire",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(restricted(
        ObjectFilter::attached_self(),
        Restriction::DoesntUntap,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever another creature enters, untap this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_mana_value(3),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target creature with mana value 3 or less."),
    )
}
