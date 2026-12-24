use crate::helpers::*;
use crate::ids::RENEGADE_DOPPELGANGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Renegade Doppelganger: Whenever another creature you control enters, you may have this creature become a copy of that creature until end of turn. (If it does, it loses this ability for the rest of the turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENEGADE_DOPPELGANGER,
        "Renegade Doppelganger",
        "{1}{U}",
        &["Shapeshifter"],
        0,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Triggering,
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("Whenever another creature you control enters, you may have this creature become a copy of that creature until end of turn."),
    )
}
