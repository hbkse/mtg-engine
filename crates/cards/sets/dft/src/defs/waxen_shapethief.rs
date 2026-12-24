use crate::ids::WAXEN_SHAPETHIEF;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Waxen Shapethief: Flash
// You may have this creature enter as a copy of an artifact or creature you control.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAXEN_SHAPETHIEF,
        "Waxen Shapethief",
        "{3}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        // Rules 707.9, 614.1c.
        of: ObjectFilter::permanent()
            .any_type(&[CardType::Artifact, CardType::Creature])
            .you_control(),
        except: CopyExceptions::default(),
        then: None,
    }))
    .with_ability(Ability::cycling("{2}"))
}
