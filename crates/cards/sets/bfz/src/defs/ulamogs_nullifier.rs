use crate::helpers::*;
use crate::ids::ULAMOGS_NULLIFIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ulamog's Nullifier: Devoid (This card has no color.)
// Flash
// Flying
// When this creature enters, you may put two cards your opponents own from exile into their owners' graveyards. If you do, counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ULAMOGS_NULLIFIER, "Ulamog's Nullifier", "{2}{U}{B}", &["Eldrazi", "Processor"], 2, 3)
        .devoid()
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        // Rules 118.12 / 118.3: "you may put ... If you do".
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::spell())],
                Effect::if_you_put_into_graveyard(opponent_card_in_exile(), 2, Effect::counter(0)),
            )
            .with_text("When this creature enters, you may put two cards your opponents own from exile into their owners' graveyards. If you do, counter target spell."),
        )
}
