use crate::helpers::*;
use crate::ids::ELUSIVE_SPELLFIST;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};

// Elusive Spellfist: Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELUSIVE_SPELLFIST,
        "Elusive Spellfist",
        "{1}{U}",
        &["Human", "Monk"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn and can't be blocked this turn."),
    )
}
