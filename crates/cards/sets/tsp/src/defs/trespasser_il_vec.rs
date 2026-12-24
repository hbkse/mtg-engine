use crate::ids::TRESPASSER_IL_VEC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Trespasser il-Vec: Discard a card: This creature gains shadow until end of turn. (It can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRESPASSER_IL_VEC,
        "Trespasser il-Vec",
        "{2}{B}",
        &["Human", "Rogue"],
        3,
        1,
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
