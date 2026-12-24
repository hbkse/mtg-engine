use crate::ids::DEATH_FRENZY;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Death Frenzy: All creatures get -2/-2 until end of turn. Whenever a creature dies this turn, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_FRENZY, "Death Frenzy", "{3}{B}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(ObjectFilter::creature()))),
                Effect::gain_life(1),
            ),
        ]),
    )
}
