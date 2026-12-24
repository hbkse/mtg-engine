use crate::ids::COPYCROOK;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Copycrook: You may have this creature enter as a copy of any creature on the battlefield, except it has "Whenever this creature attacks, it connives." (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COPYCROOK,
        "Copycrook",
        "{2}{U}{U}",
        &["Shapeshifter", "Rogue"],
        0,
        0,
    )
    // Rule 707.9a: the ability is part of the copy's copiable values; not
    // copying anything, it doesn't have it.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_abilities: vec![
                Ability::triggered(Trigger::this_attacks(), vec![], Effect::connive())
                    .with_text("Whenever this creature attacks, it connives."),
            ],
            ..Default::default()
        },
        then: None,
    }))
}
