use crate::helpers::*;
use crate::ids::RELENTLESS_DREDNOK;
use mtg_engine_core::ability::{Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};

// Relentless Drednok: Lifelink
// {2}{B}, Exile this card from your graveyard: You draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELENTLESS_DREDNOK,
        "Relentless Drednok",
        "{B}",
        &["Robot"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Lifelink])
    .with_ability(
        from_graveyard(
            vec![mana("{2}{B}"), Cost::ExileThis],
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            false,
        )
        .with_text("{2}{B}, Exile this card from your graveyard: You draw a card and lose 1 life."),
    )
}
