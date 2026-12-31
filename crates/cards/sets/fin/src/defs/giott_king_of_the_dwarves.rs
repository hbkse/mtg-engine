use crate::helpers::this_or;
use crate::ids::GIOTT_KING_OF_THE_DWARVES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Giott, King of the Dwarves: Double strike
// Whenever Giott or another Dwarf you control enters and whenever an Equipment you control enters, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIOTT_KING_OF_THE_DWARVES,
        "Giott, King of the Dwarves",
        "{R}{W}",
        &["Dwarf", "Noble"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                // Giott is a Dwarf, so "Giott or another Dwarf you control".
                Trigger::enters(this_or(ObjectFilter::permanent().subtype("Dwarf").you_control())),
                Trigger::enters(ObjectFilter::permanent().subtype("Equipment").you_control()),
            ]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever Giott or another Dwarf you control enters and whenever an Equipment you control enters, you may discard a card. If you do, draw a card."),
    )
}
