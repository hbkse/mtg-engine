use crate::ids::FULL_BORE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Full Bore: Target creature you control gets +3/+2 until end of turn. If that creature was cast for its warp cost, it also gains trample and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FULL_BORE, "Full Bore", "{R}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 3, 2),
            Effect::If {
                condition: Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .alternative_cost_paid(AlternativeCost::Warp),
                },
                then: Box::new(Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ])),
                otherwise: None,
            },
        ]),
    )
}
