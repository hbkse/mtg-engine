use crate::helpers::*;
use crate::ids::EXCHANGE_OF_WORDS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::TargetSpec;

// Exchange of Words: When this enchantment enters, choose two target creatures. For as long as this enchantment remains on the battlefield, exchange the text boxes of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EXCHANGE_OF_WORDS, "Exchange of Words", "{1}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature(), TargetSpec::creature()],
            // Rules 612.5 / 611.2b.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::ExchangeTextBoxes {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }),
            },
        )
        .with_text("When this enchantment enters, choose two target creatures. For as long as this enchantment remains on the battlefield, exchange the text boxes of those creatures."),
    )
}
