use crate::ids::CURSED_MIRROR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Cursed Mirror: {T}: Add {R}.
// As this artifact enters, you may have it become a copy of any creature on the battlefield until end of turn, except it has haste.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CURSED_MIRROR, "Cursed Mirror", "{2}{R}")
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        // Rules 614.1c, 614.12a, 611.2a, 707.9a: it becomes the copy as it
        // enters, with a duration, unlike entering as a copy.
        .with_ability(Ability::as_enters_may_choose_object(
            ObjectFilter::creature(),
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::named("chosen"),
                except: CopyExceptions {
                    add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ))
}
