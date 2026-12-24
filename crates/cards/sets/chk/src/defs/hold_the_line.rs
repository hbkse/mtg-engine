use crate::ids::HOLD_THE_LINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Hold the Line: Blocking creatures get +7/+7 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOLD_THE_LINE, "Hold the Line", "{1}{W}{W}").spell(
        vec![],
        // Rule 506.4: blocking is in combat and not attacking.
        Effect::Pump {
            what: Objects::Matching(
                ObjectFilter::creature()
                    .in_combat()
                    .with(Predicate::Not(Box::new(Predicate::Attacking))),
            ),
            power: Amount::Fixed(7),
            toughness: Amount::Fixed(7),
        },
    )
}
