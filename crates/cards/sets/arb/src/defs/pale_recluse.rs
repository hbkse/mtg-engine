use crate::ids::PALE_RECLUSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Pale Recluse: Reach (This creature can block creatures with flying.)
// Forestcycling {2}, plainscycling {2} ({2}, Discard this card: Search your library for a Forest or Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALE_RECLUSE, "Pale Recluse", "{4}{G}{W}", &["Spider"], 4, 5)
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::typecycling("Forest", "{2}"))
        .with_ability(Ability::typecycling("Plains", "{2}"))
}
