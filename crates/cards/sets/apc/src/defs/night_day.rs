use crate::ids::NIGHT_DAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Night // Day
// Night ({B}, Instant): Target creature gets -1/-1 until end of turn.
// Day ({2}{W}, Instant): Creatures target player controls get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    let id = NIGHT_DAY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Night", "{B}")
            .spell(vec![TargetSpec::creature()], Effect::pump(0, -1, -1)),
        CardDefinition::instant(id, "Day", "{2}{W}").spell(
            vec![TargetSpec::player()],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ),
    )
}
