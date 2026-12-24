use crate::helpers::*;
use crate::ids::GARNA_THE_BLOODFLAME;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Garna, the Bloodflame: Flash
// When Garna enters, return to your hand all creature cards in your graveyard that were put there from anywhere this turn.
// Other creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARNA_THE_BLOODFLAME,
        "Garna, the Bloodflame",
        "{3}{B}{R}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature)
                .entered_zone_this_turn(),
        )))
        .with_text("When Garna enters, return to your hand all creature cards in your graveyard that were put there from anywhere this turn."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Haste,
    ))
}
