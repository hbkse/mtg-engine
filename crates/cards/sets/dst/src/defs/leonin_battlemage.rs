use crate::ids::LEONIN_BATTLEMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Leonin Battlemage: {T}: Target creature gets +1/+1 until end of turn.
// Whenever you cast a spell, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_BATTLEMAGE,
        "Leonin Battlemage",
        "{3}{W}",
        &["Cat", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{T}: Target creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you cast a spell, you may untap this creature."),
    )
}
