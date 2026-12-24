use crate::helpers::*;
use crate::ids::TASIGUR_THE_GOLDEN_FANG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tasigur, the Golden Fang: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// {2}{G/U}{G/U}: Mill two cards, then return a nonland card of an opponent's choice from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TASIGUR_THE_GOLDEN_FANG, "Tasigur, the Golden Fang", "{5}{B}", &["Human", "Shaman"], 4, 5)
    .legendary()
    .with_keywords(&[Keyword::Delve])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G/U}{G/U}")],
            vec![],
            Effect::seq(vec![
                Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(2) },
                // Rule 608.2d: an opponent chooses which of your cards.
                Effect::choose_objects(
                    PlayerRef::EachOpponent,
                    ObjectFilter::card_in_graveyard().you_own().not_type(CardType::Land),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("{2}{G/U}{G/U}: Mill two cards, then return a nonland card of an opponent's choice from your graveyard to your hand."),
    )
}
