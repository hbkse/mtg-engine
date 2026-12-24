use crate::ids::SCUTTLING_DEATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scuttling Death: Sacrifice this creature: Target creature gets -1/-1 until end of turn.
// Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCUTTLING_DEATH,
        "Scuttling Death",
        "{4}{B}",
        &["Spirit"],
        4,
        2,
    )
    .with_ability(Ability::soulshift(4))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("Sacrifice this creature: Target creature gets -1/-1 until end of turn."),
    )
}
