use crate::helpers::*;
use crate::ids::GLISTENING_DAWN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Glistening Dawn: Incubate X twice, where X is the number of lands you control. (To incubate X, create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLISTENING_DAWN, "Glistening Dawn", "{2}{G}{G}").spell(
        vec![],
        Effect::Repeat {
            times: Amount::Fixed(2),
            effect: Box::new(Effect::incubate(count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ))),
        },
    )
}
