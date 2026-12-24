use crate::ids::RYAN_SINCLAIR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Effect, ExileUntil, LibraryPosition, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::ObjectFilter;

// Ryan Sinclair: Whenever Ryan attacks, exile cards from the top of your library until you exile a nonland card. You may cast the exiled card without paying its mana cost if it's a spell with mana value less than or equal to Ryan's power. Put the exiled cards not cast this way on the bottom of your library in a random order.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RYAN_SINCLAIR, "Ryan Sinclair", "{2}{R}", &["Human"], 2, 2)
        .legendary()
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(
                        ObjectFilter::card_in_exile().not_type(CardType::Land),
                    ),
                    with_source: false,
                }
                .named("exiled"),
                // Rule 601.2b: the mana value of the spell, not of the card.
                Effect::may_cast(
                    Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .not_type(CardType::Land)
                            .among(Objects::named("exiled")),
                    ),
                    true,
                )
                .cast_mana_value_at_most(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                // A card cast this way has left exile (rule 400.7).
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                    ),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]))
            .with_text("Whenever Ryan attacks, exile cards from the top of your library until you exile a nonland card. You may cast the exiled card without paying its mana cost if it's a spell with mana value less than or equal to Ryan's power. Put the exiled cards not cast this way on the bottom of your library in a random order."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
