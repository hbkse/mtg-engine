use crate::helpers::*;
use crate::ids::CALAMITY_OF_THE_TITANS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Calamity of the Titans: As an additional cost to cast this spell, reveal a colorless creature card from your hand.
// Exile each creature and planeswalker with mana value less than the revealed card's mana value.
pub fn card() -> CardDefinition {
    // "Less than": at most one less, as the card is or last was in hand.
    let one_less = Amount::Minus(
        Box::new(Amount::Quantity {
            of: Objects::PaidForCost,
            what: Quantity::ManaValue,
        }),
        Box::new(Amount::Fixed(1)),
    );
    CardDefinition::sorcery(
        CALAMITY_OF_THE_TITANS,
        "Calamity of the Titans",
        "{4}{C}{C}",
    )
    .with_ability(Ability::AdditionalCost(Cost::RevealFromHand(
        ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            .colorless(),
    )))
    .spell(
        vec![],
        Effect::exile(Objects::Matching(
            creature_or_planeswalker().max_mana_value_amount(one_less),
        )),
    )
}
