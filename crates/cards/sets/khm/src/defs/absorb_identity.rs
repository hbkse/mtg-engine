use crate::ids::ABSORB_IDENTITY;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Absorb Identity: Return target creature to its owner's hand. You may have Shapeshifters you control become copies of that creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABSORB_IDENTITY, "Absorb Identity", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)).named("returned"),
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Shapeshifter")
                            .you_control(),
                    ),
                    // The creature as it last existed on the battlefield.
                    of: Objects::named("returned"),
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: true,
                }),
            },
        ]),
    )
}
