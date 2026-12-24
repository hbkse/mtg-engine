use crate::ids::FADE_FROM_MEMORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fade from Memory: Exile target card from a graveyard.
// Cycling {B} ({B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FADE_FROM_MEMORY, "Fade from Memory", "{B}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{B}"))
}
