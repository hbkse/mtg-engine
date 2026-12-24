use crate::helpers::control_at_least;
use crate::ids::IRONWILL_FORGER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Ironwill Forger: Lieutenant — At the beginning of combat on your turn, if you control your commander, target nonlegendary creature you control gains myriad until end of turn. (Whenever it attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONWILL_FORGER,
        "Ironwill Forger",
        "{3}{W}",
        &["Orc", "Artificer"],
        3,
        3,
    )
    .with_ability(
        // Rule 903.3: "your commander" is the commander of your deck.
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(
                ObjectFilter::permanent()
                    .commander()
                    .owned_by(ControllerFilter::You),
                1,
            ),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_supertype(Supertype::Legendary)
                    .you_control(),
            )],
            Effect::gain_ability(Objects::Target(0), Ability::myriad()),
        )
        .with_text("Lieutenant — At the beginning of combat on your turn, if you control your commander, target nonlegendary creature you control gains myriad until end of turn."),
    )
}
