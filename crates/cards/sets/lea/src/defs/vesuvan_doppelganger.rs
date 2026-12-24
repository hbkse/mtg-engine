use crate::ids::VESUVAN_DOPPELGANGER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vesuvan Doppelganger: You may have this creature enter as a copy of any creature on the battlefield, except it doesn't copy that creature's color and it has "At the beginning of your upkeep, you may have this creature become a copy of target creature, except it doesn't copy that creature's color and it has this ability."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VESUVAN_DOPPELGANGER,
        "Vesuvan Doppelganger",
        "{3}{U}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: mtg_engine_core::ability::CopyExceptions {
            keep_color: true,
            add_abilities: vec![Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::Target(0),
                        except: mtg_engine_core::ability::CopyExceptions {
                            keep_color: true,
                            ..Default::default()
                        },
                        keep_this_ability: true,
                        until_end_of_turn: false,
                    }),
                },
            )
            .with_text("At the beginning of your upkeep, you may have this creature become a copy of target creature, except it doesn't copy that creature's color and it has this ability.")],
            ..Default::default()
        },
        then: None,
    }))
}
