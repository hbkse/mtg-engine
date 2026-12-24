use crate::helpers::*;
use crate::ids::BREACHING_DRAGONSTORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Breaching Dragonstorm: When this enchantment enters, exile cards from the top of your library until you exile a nonland card. You may cast it without paying its mana cost if that spell's mana value is 8 or less. If you don't, put that card into your hand.
// When a Dragon you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    let nonland_in_exile = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    CardDefinition::enchantment(BREACHING_DRAGONSTORM, "Breaching Dragonstorm", "{4}{R}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(nonland_in_exile()),
                    with_source: false,
                }.named("exiled"),
                // "It": the nonland card; castable only with mana value 8 or less.
                Effect::CastIfAble {
less: 0,
                    what: Objects::Matching(nonland_in_exile().among(Objects::named("exiled"))),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    // "That spell's mana value" (601.3, 716.3), not the card's.
                    spell_max_mana_value: Some(Amount::Fixed(8)),
                    spells: None,
                },
                // "If you don't": the nonland card is still in exile (the
                // lands exiled before it stay there).
                Effect::ReturnToHand(Objects::Matching(
                    nonland_in_exile().among(Objects::named("exiled")),
                )),
            ]))
            .with_text("When this enchantment enters, exile cards from the top of your library until you exile a nonland card. You may cast it without paying its mana cost if that spell's mana value is 8 or less. If you don't, put that card into your hand."),
        )
        .with_ability(dragonstorm_return())
}
