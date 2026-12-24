use crate::ids::CRAFTY_CUTPURSE;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Crafty Cutpurse: Flash
// When this creature enters, each token that would be created under an opponent's control this turn is created under your control instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAFTY_CUTPURSE,
        "Crafty Cutpurse",
        "{3}{U}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        // Rules 614.1a / 616.1b: a replacement effect until end of turn.
        Ability::when_enters(Effect::this_turn_only(StaticAbility::Replace {
            event: ProposedEvent::Enters {
                what: ObjectFilter::permanent().token(true).opponent_controls(),
            },
            instead: Instead::EntersUnderYourControl,
        }))
        .with_text("When this creature enters, each token that would be created under an opponent's control this turn is created under your control instead."),
    )
}
