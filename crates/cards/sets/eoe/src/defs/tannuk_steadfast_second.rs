use crate::ids::TANNUK_STEADFAST_SECOND;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Tannuk, Steadfast Second: Other creatures you control have haste.
// Artifact cards and red creature cards in your hand have warp {2}{R}. (You may cast a card from your hand for its warp cost. Exile that permanent at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANNUK_STEADFAST_SECOND,
        "Tannuk, Steadfast Second",
        "{2}{R}{R}",
        &["Kavu", "Pilot"],
        3,
        5,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control().other(),
        Keyword::Haste,
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_hand().you_own().any_of(vec![
            ObjectFilter::card_in_hand().with_type(CardType::Artifact),
            ObjectFilter::card_in_hand()
                .with_type(CardType::Creature)
                .color(Color::Red),
        ]),
        ability: Box::new(Ability::warp("{2}{R}")),
    }))
}
