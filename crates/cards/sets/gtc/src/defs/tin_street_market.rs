use crate::ids::TIN_STREET_MARKET;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tin Street Market: Enchant land
// Enchanted land has "{T}, Discard a card: Draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TIN_STREET_MARKET,
        "Tin Street Market",
        "{4}{R}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::DiscardMatching(ObjectFilter::card_in_hand().you_control()),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{T}, Discard a card: Draw a card."),
        ),
    }))
}
