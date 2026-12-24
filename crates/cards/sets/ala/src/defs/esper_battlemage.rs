use crate::helpers::*;
use crate::ids::ESPER_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Esper Battlemage: {W}, {T}: Prevent the next 2 damage that would be dealt to you this turn.
// {B}, {T}: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESPER_BATTLEMAGE,
        "Esper Battlemage",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next(Amount::Fixed(2))
                .effect(),
        )
        .with_text("{W}, {T}: Prevent the next 2 damage that would be dealt to you this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("{B}, {T}: Target creature gets -1/-1 until end of turn."),
    )
}
