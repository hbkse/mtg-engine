use crate::helpers::*;
use crate::ids::PLAXMANTA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Plaxmanta: Flash
// When this creature enters, creatures you control gain shroud until end of turn. (They can't be the targets of spells or abilities.)
// When this creature enters, sacrifice it unless {G} was spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAXMANTA, "Plaxmanta", "{1}{U}", &["Beast"], 2, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(Effect::gain_keyword(
                // The creatures at resolution (611.2c).
                Objects::Matching(creatures_you_control()),
                Keyword::Shroud,
            ))
            .with_text("When this creature enters, creatures you control gain shroud until end of turn. (They can't be the targets of spells or abilities.)"),
        )
        .with_ability(
            Ability::when_enters(Effect::when(
                Condition::Not(Box::new(spent(ManaType::Green))),
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            ))
            .with_text("When this creature enters, sacrifice it unless {G} was spent to cast it."),
        )
}
