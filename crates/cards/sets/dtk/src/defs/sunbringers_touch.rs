use crate::helpers::*;
use crate::ids::SUNBRINGERS_TOUCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Sunbringer's Touch: Bolster X, where X is the number of cards in your hand. Each creature you control with a +1/+1 counter on it gains trample until end of turn. (To bolster X, choose a creature with the least toughness among creatures you control and put X +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUNBRINGERS_TOUCH, "Sunbringer's Touch", "{2}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::bolster(count(ObjectFilter::card_in_hand().you_control())),
            Effect::gain_keyword(
                Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
                Keyword::Trample,
            ),
        ]),
    )
}
