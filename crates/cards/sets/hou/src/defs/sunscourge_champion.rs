use crate::ids::SUNSCOURGE_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// When this creature enters, you gain life equal to its power.
// Eternalize—{2}{W}{W}, Discard a card. ({2}{W}{W}, Discard a card, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Wizard with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSCOURGE_CHAMPION,
        "Sunscourge Champion",
        "{2}{W}",
        &["Human", "Wizard"],
        2,
        3,
    )
    // Rule 608.2h: its power as the ability resolves (or as it last
    // existed).
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature enters, you gain life equal to its power."),
    )
    .with_ability(Ability::eternalize_with(
        "{2}{W}{W}",
        vec![Cost::DiscardCard],
        "{2}{W}{W}, Discard a card",
    ))
}
