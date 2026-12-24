use crate::ids::WATERKIN_SHAMAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Waterkin Shaman: Whenever a creature you control with flying enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATERKIN_SHAMAN,
        "Waterkin Shaman",
        "{1}{U}",
        &["Elemental", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::creature()
                    .you_control()
                    .with_keyword(Keyword::Flying),
            ),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever a creature you control with flying enters, this creature gets +1/+1 until end of turn."),
    )
}
