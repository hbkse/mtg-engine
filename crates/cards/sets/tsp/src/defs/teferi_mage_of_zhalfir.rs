use crate::ids::TEFERI_MAGE_OF_ZHALFIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Teferi, Mage of Zhalfir: Flash
// Creature cards you own that aren't on the battlefield have flash.
// Each opponent can cast spells only any time they could cast a sorcery.
pub fn card() -> CardDefinition {
    // Rule 613.1f: one static per place the cards can be.
    let have_flash = |cards: ObjectFilter| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: cards.with_type(CardType::Creature).you_own(),
            ability: Box::new(Ability::Keyword(Keyword::Flash)),
        })
    };
    CardDefinition::creature(
        TEFERI_MAGE_OF_ZHALFIR,
        "Teferi, Mage of Zhalfir",
        "{2}{U}{U}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(have_flash(ObjectFilter::card_in_hand()))
    .with_ability(have_flash(ObjectFilter::card_in_exile()))
    .with_ability(have_flash(ObjectFilter::card_in_graveyard()))
    .with_ability(have_flash(ObjectFilter::card_in_library()))
    // Rule 108.2: a spell cast from a card you own is that card.
    .with_ability(have_flash(ObjectFilter::spell().represented_by_card()))
    // Rules 101.2 / 613.10.
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::Opponent,
        ability: Box::new(StaticAbility::CastOnlyAsSorcery),
    }))
}
