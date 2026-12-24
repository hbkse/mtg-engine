use crate::ids::SARKHAN_SOUL_AFLAME;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sarkhan, Soul Aflame: Dragon spells you cast cost {1} less to cast.
// Whenever a Dragon you control enters, you may have Sarkhan become a copy of it until end of turn, except its name is Sarkhan, Soul Aflame and it's legendary in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARKHAN_SOUL_AFLAME,
        "Sarkhan, Soul Aflame",
        "{1}{U}{R}",
        &["Human", "Shaman"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Dragon"),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Dragon").you_control()),
            vec![],
            // Rules 707.9b-c: the exceptions are part of the copy.
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Triggering,
                    except: CopyExceptions {
                        name: Some("Sarkhan, Soul Aflame".into()),
                        add_supertypes: vec![Supertype::Legendary],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("Whenever a Dragon you control enters, you may have Sarkhan become a copy of it until end of turn, except its name is Sarkhan, Soul Aflame and it's legendary in addition to its other types."),
    )
}
