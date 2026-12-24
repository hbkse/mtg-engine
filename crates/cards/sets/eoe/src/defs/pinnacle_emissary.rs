use crate::helpers::*;
use crate::ids::PINNACLE_EMISSARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pinnacle Emissary: Whenever you cast an artifact spell, create a 1/1 colorless Drone artifact creature token with flying and "This token can block only creatures with flying."
// Warp {U/R} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PINNACLE_EMISSARY,
        "Pinnacle Emissary",
        "{1}{U}{R}",
        &["Robot"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Artifact)),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::DRONE_1_1_COLORLESS), 1),
        )
        .with_text("Whenever you cast an artifact spell, create a 1/1 colorless Drone artifact creature token with flying and \"This token can block only creatures with flying.\""),
    )
    .with_ability(Ability::warp("{U/R}"))
}
