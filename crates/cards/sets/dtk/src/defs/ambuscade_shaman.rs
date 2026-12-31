use crate::helpers::*;
use crate::ids::AMBUSCADE_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ambuscade Shaman: Whenever this creature or another creature you control enters, that creature gets +2/+2 until end of turn.
// Dash {3}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMBUSCADE_SHAMAN, "Ambuscade Shaman", "{2}{B}", &["Orc", "Shaman"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::enters(this_or(creatures_you_control())),
                vec![],
                Effect::pump(Objects::Triggering, 2, 2),
            )
            .with_text("Whenever this creature or another creature you control enters, that creature gets +2/+2 until end of turn."),
        )
        .dash("{3}{B}")
}
