use crate::helpers::*;
use crate::ids::SPECTRAL_FORCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Spectral Force: Trample
// Whenever this creature attacks, if defending player controls no black permanents, it doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_FORCE,
        "Spectral Force",
        "{3}{G}{G}",
        &["Elemental", "Spirit"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Not(Box::new(one_exists(
                ObjectFilter::permanent()
                    .color(Color::Black)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            ))),
            vec![],
            // Rule 611.2a: "your next untap step".
            Effect::doesnt_untap_during_next_untap_step(Objects::This, Some(PlayerRef::Controller)),
        )
        .with_text("Whenever this creature attacks, if defending player controls no black permanents, it doesn't untap during your next untap step."),
    )
}
