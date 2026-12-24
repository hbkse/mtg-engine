use crate::helpers::ice_age::pitch;
use crate::helpers::*;
use crate::ids::CONTAGION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Contagion: You may pay 1 life and exile a black card from your hand rather than pay this spell's mana cost.
// Distribute two -2/-1 counters among one or two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONTAGION, "Contagion", "{3}{B}{B}")
        .with_ability(pitch(Color::Black, 1))
        .spell(
            vec![TargetSpec::creature().divided_among_at_most(2, 2)],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::power_toughness(-2, -1),
                count: Amount::Listings,
            },
        )
}
