use crate::ids::CALLIDUS_ASSASSIN;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec};

// Callidus Assassin: Flash
// Polymorphine — You may have this creature enter tapped as a copy of any creature on the battlefield, except it has "When this creature enters, destroy up to one other target creature with the same name as this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CALLIDUS_ASSASSIN, "Callidus Assassin", "{4}{U}{B}", &["Human", "Shapeshifter", "Assassin"], 3, 3)
        .with_keywords(&[Keyword::Flash])
        // Rules 614.1c / 707.9a: it enters tapped, and has the ability, only
        // as a copy.
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions {
                add_abilities: vec![
                    Ability::triggered(
                        Trigger::this_enters(),
                        vec![TargetSpec::object(ObjectFilter::creature().other().shares(SharedQuality::Name, ObjectFilter::attached_self())).optional()],
                        Effect::Destroy(Objects::Target(0)),
                    )
                    .with_text("When this creature enters, destroy up to one other target creature with the same name as this creature."),
                ],
                enters_tapped: true,
                ..Default::default()
            },
            then: None,
        }))
}
