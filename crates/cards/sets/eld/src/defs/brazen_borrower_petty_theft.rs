use crate::helpers::*;
use crate::ids::BRAZEN_BORROWER_PETTY_THEFT;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brazen Borrower: Flash
// Flying
// This creature can block only creatures with flying.
// // Petty Theft: Return target nonland permanent an opponent controls to its owner's hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAZEN_BORROWER_PETTY_THEFT,
        "Brazen Borrower",
        "{1}{U}{U}",
        &["Faerie", "Rogue"],
        3,
        1,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
    }))
    .with_adventure(
        CardDefinition::instant(BRAZEN_BORROWER_PETTY_THEFT, "Petty Theft", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
    )
}
