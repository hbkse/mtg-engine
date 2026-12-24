use crate::ids::CHAMELEON_MASTER_OF_DISGUISE;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Chameleon, Master of Disguise: You may have Chameleon enter as a copy of a creature you control, except his name is Chameleon, Master of Disguise.
// Mayhem {2}{U} (You may cast this card from your graveyard for {2}{U} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMELEON_MASTER_OF_DISGUISE,
        "Chameleon, Master of Disguise",
        "{3}{U}",
        &["Human", "Shapeshifter", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature().you_control(),
        except: CopyExceptions {
            name: Some("Chameleon, Master of Disguise".to_string()),
            ..Default::default()
        },
        then: None,
    }))
    .with_ability(Ability::mayhem("{2}{U}"))
}
