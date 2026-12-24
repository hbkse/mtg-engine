use crate::helpers::*;
use crate::ids::{FANG_FEARLESS_LCIE, RAGNAROK_DIVINE_DELIVERANCE, VANILLE_CHEERFUL_LCIE};
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Fang, Fearless l'Cie: Whenever one or more cards leave your graveyard, you draw a card and you lose 1 life. This ability triggers only once each turn.
// (Melds with Vanille, Cheerful l'Cie.)
// The meld reminder text is not rules text; the meld pair is card data
// (rule 713.1): Vanille's ability melds them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANG_FEARLESS_LCIE,
        "Fang, Fearless l'Cie",
        "{2}{B}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .legendary()
    .melds_with(VANILLE_CHEERFUL_LCIE, RAGNAROK_DIVINE_DELIVERANCE)
    .with_ability(
        Ability::triggered_once_per_turn(
            cards_leave_your_graveyard(),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever one or more cards leave your graveyard, you draw a card and you lose 1 life. This ability triggers only once each turn."),
    )
}
