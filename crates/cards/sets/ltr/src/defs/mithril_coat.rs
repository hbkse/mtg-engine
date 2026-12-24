use crate::helpers::*;
use crate::ids::MITHRIL_COAT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mithril Coat: Flash
// Indestructible
// When Mithril Coat enters, attach it to target legendary creature you control.
// Equipped creature has indestructible.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MITHRIL_COAT, "Mithril Coat", "{3}", "{3}")
        .legendary()
        .with_keywords(&[Keyword::Flash, Keyword::Indestructible])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    creatures_you_control().supertype(Supertype::Legendary),
                )],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text(
                "When Mithril Coat enters, attach it to target legendary creature you control.",
            ),
        )
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::Indestructible,
        ))
}
