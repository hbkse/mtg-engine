use crate::helpers::*;
use crate::ids::VITO_THORN_OF_THE_DUSK_ROSE;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vito, Thorn of the Dusk Rose: Whenever you gain life, target opponent loses that much life.
// {3}{B}{B}: Creatures you control gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VITO_THORN_OF_THE_DUSK_ROSE,
        "Vito, Thorn of the Dusk Rose",
        "{2}{B}",
        &["Vampire", "Cleric"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever you gain life, target opponent loses that much life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}{B}")],
            vec![],
            // Rule 611.2c: the creatures you control as it resolves.
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Lifelink),
        )
        .with_text("{3}{B}{B}: Creatures you control gain lifelink until end of turn."),
    )
}
