use crate::ids::PRETENDERS_CLAIM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Pretender's Claim: Enchant creature
// Whenever enchanted creature becomes blocked, tap all lands defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRETENDERS_CLAIM,
        "Pretender's Claim",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // Rule 509.3c.
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Tap(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            )),
        )
        .with_text(
            "Whenever enchanted creature becomes blocked, tap all lands defending player controls.",
        ),
    )
}
