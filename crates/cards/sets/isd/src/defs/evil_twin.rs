use crate::helpers::*;
use crate::ids::EVIL_TWIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Evil Twin: You may have this creature enter as a copy of any creature on the battlefield, except it has "{U}{B}, {T}: Destroy target creature with the same name as this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(EVIL_TWIN, "Evil Twin", "{2}{U}{B}", &["Shapeshifter"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions {
                add_abilities: vec![
                    Ability::activated(
                        vec![mana("{U}{B}"), Cost::Tap],
                        vec![TargetSpec::object(
                            ObjectFilter::creature()
                                .shares(SharedQuality::Name, ObjectFilter::attached_self()),
                        )],
                        Effect::Destroy(Objects::Target(0)),
                    )
                    .with_text(
                        "{U}{B}, {T}: Destroy target creature with the same name as this creature.",
                    ),
                ],
                ..Default::default()
            },
            then: None,
        }))
}
