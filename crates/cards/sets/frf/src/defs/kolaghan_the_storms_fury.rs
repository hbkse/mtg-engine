use crate::helpers::*;
use crate::ids::KOLAGHAN_THE_STORMS_FURY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Kolaghan, the Storm's Fury: Flying
// Whenever a Dragon you control attacks, creatures you control get +1/+0 until end of turn.
// Dash {3}{B}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOLAGHAN_THE_STORMS_FURY, "Kolaghan, the Storm's Fury", "{3}{B}{R}", &["Dragon"], 4, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::creature().subtype("Dragon").you_control()),
                vec![],
                pump_team(1, 0),
            )
            .with_text("Whenever a Dragon you control attacks, creatures you control get +1/+0 until end of turn."),
        )
        .dash("{3}{B}{R}")
}
