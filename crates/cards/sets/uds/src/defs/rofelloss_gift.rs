use crate::helpers::*;
use crate::ids::ROFELLOSS_GIFT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Rofellos's Gift: Reveal any number of green cards in your hand. Return an enchantment card from your graveyard to your hand for each card revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROFELLOSS_GIFT, "Rofellos's Gift", "{G}").spell(
        vec![],
        Effect::seq(vec![
            reveal_any_number(cards_of(Color::Green)),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Enchantment)
                    .you_own(),
                count: cards_revealed(),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    )
}
