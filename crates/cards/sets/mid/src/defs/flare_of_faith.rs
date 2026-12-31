use crate::ids::FLARE_OF_FAITH;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flare of Faith: Target creature gets +2/+2 until end of turn. If it's a Human, instead it gets +3/+3 and gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLARE_OF_FAITH, "Flare of Faith", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().subtype("Human"),
            },
            Effect::seq(vec![
                Effect::pump(0, 3, 3),
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ]),
            Effect::pump(0, 2, 2),
        ),
    )
}
