use crate::ids::SUNFRILL_IMITATOR;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunfrill Imitator: Whenever this creature attacks, you may have it become a copy of another target Dinosaur you control, except its name is Sunfrill Imitator and it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNFRILL_IMITATOR,
        "Sunfrill Imitator",
        "{2}{G}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Dinosaur")
                    .you_control()
                    .other(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions {
                        name: Some("Sunfrill Imitator".to_string()),
                        ..Default::default()
                    },
                    keep_this_ability: true,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("Whenever this creature attacks, you may have it become a copy of another target Dinosaur you control, except its name is Sunfrill Imitator and it has this ability."),
    )
}
