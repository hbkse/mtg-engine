use crate::ids::CRYPTOPLASM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cryptoplasm: At the beginning of your upkeep, you may have this creature become a copy of another target creature, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYPTOPLASM,
        "Cryptoplasm",
        "{1}{U}{U}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: true,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("At the beginning of your upkeep, you may have this creature become a copy of another target creature, except it has this ability."),
    )
}
