use crate::ids::YAHENNIS_EXPERTISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Yahenni's Expertise: All creatures get -3/-3 until end of turn.
// You may cast a spell with mana value 3 or less from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(YAHENNIS_EXPERTISE, "Yahenni's Expertise", "{2}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-3),
                toughness: Amount::Fixed(-3),
            },
            Effect::may_cast(
                Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                true,
            )
            .cast_mana_value_at_most(Amount::Fixed(3)),
        ]),
    )
}
