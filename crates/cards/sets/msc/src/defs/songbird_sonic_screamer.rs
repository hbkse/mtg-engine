use crate::ids::SONGBIRD_SONIC_SCREAMER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Songbird, Sonic Screamer: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Discard a card: Songbird gains flying until end of turn. (She can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SONGBIRD_SONIC_SCREAMER,
        "Songbird, Sonic Screamer",
        "{1}{B}",
        &["Human", "Villain"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Discard a card: Songbird gains flying until end of turn."),
    )
}
