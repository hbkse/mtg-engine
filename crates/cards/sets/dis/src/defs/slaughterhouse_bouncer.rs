use crate::helpers::*;
use crate::ids::SLAUGHTERHOUSE_BOUNCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Slaughterhouse Bouncer: Hellbent — When this creature dies, if you have no cards in hand, target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLAUGHTERHOUSE_BOUNCER,
        "Slaughterhouse Bouncer",
        "{4}{B}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if", checked as it dies and on resolution.
        Ability::triggered_if(
            Trigger::this_dies(),
            hellbent(),
            vec![TargetSpec::creature()],
            Effect::pump(0, -3, -3),
        )
        .with_text("Hellbent — When this creature dies, if you have no cards in hand, target creature gets -3/-3 until end of turn."),
    )
}
