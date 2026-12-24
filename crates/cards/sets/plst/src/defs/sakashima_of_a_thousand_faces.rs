use crate::ids::SAKASHIMA_OF_A_THOUSAND_FACES;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sakashima of a Thousand Faces: You may have Sakashima enter as a copy of another creature you control, except it has Sakashima's other abilities.
// The "legend rule" doesn't apply to permanents you control.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let no_legend_rule = || {
        Ability::Static(StaticAbility::LegendRuleDoesntApply {
            filter: ObjectFilter::permanent().you_control(),
        })
    };
    CardDefinition::creature(
        SAKASHIMA_OF_A_THOUSAND_FACES,
        "Sakashima of a Thousand Faces",
        "{3}{U}",
        &["Human", "Rogue"],
        3,
        1,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    // Rules 707.9a / 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature().you_control().other(),
        except: CopyExceptions {
            add_abilities: vec![
                Ability::Keyword(mtg_engine_core::ability::Keyword::Partner),
                no_legend_rule(),
            ],
            ..Default::default()
        },
        then: None,
    }))
    .with_ability(no_legend_rule())
}
