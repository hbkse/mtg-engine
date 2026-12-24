use crate::helpers::*;
use crate::ids::MERCURIAL_PRETENDER;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mercurial Pretender: You may have this creature enter as a copy of a creature you control, except it has "{2}{U}{U}: Return this creature to its owner's hand."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCURIAL_PRETENDER,
        "Mercurial Pretender",
        "{4}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    // Rules 707.9a / 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature().you_control(),
        except: CopyExceptions {
            add_abilities: vec![
                Ability::activated(
                    vec![mana("{2}{U}{U}")],
                    vec![],
                    Effect::ReturnToHand(Objects::This),
                )
                .with_text("{2}{U}{U}: Return this creature to its owner's hand."),
            ],
            ..Default::default()
        },
        then: None,
    }))
}
