use crate::helpers::*;
use crate::ids::UNDERCITY_UPHEAVAL;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Undercity Upheaval: Undergrowth — Distribute X +1/+1 counters among any number of target creatures you control, where X is the number of creature cards in your graveyard as you cast this spell. Creatures you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNDERCITY_UPHEAVAL, "Undercity Upheaval", "{1}{G}{G}").spell(
        // Rule 601.2d: X is counted as the spell is cast.
        vec![
            TargetSpec::object(creatures_you_control())
                .divided_amount(count(creature_card_in_your_graveyard())),
        ],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
        ]),
    )
}
