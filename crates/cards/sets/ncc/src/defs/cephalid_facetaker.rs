use crate::ids::CEPHALID_FACETAKER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Cephalid Facetaker: This creature can't be blocked.
// At the beginning of combat on your turn, you may have this creature become a copy of another target creature until end of turn, except it's 1/4 and has "This creature can't be blocked."
pub fn card() -> CardDefinition {
    let unblockable = || {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        })
    };
    CardDefinition::creature(
        CEPHALID_FACETAKER,
        "Cephalid Facetaker",
        "{2}{U}",
        &["Octopus", "Rogue"],
        1,
        4,
    )
    .with_ability(unblockable())
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions {
                        power_toughness: Some((1, 4)),
                        add_abilities: vec![unblockable()],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("At the beginning of combat on your turn, you may have this creature become a copy of another target creature until end of turn, except it's 1/4 and has \"This creature can't be blocked.\""),
    )
}
