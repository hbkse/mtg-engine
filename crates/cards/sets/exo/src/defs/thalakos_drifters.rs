use crate::ids::THALAKOS_DRIFTERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thalakos Drifters: Discard a card: This creature gains shadow until end of turn. (It can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALAKOS_DRIFTERS,
        "Thalakos Drifters",
        "{2}{U}{U}",
        &["Thalakos"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shadow),
        )
        .with_text("Discard a card: This creature gains shadow until end of turn."),
    )
}
