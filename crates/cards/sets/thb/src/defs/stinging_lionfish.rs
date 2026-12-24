use crate::helpers::*;
use crate::ids::STINGING_LIONFISH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stinging Lionfish: Whenever you cast your first spell during each opponent's turn, you may tap or untap target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STINGING_LIONFISH,
        "Stinging Lionfish",
        "{1}{U}",
        &["Fish"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            first_spell_on_opponents_turn(),
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("Whenever you cast your first spell during each opponent's turn, you may tap or untap target nonland permanent."),
    )
}
