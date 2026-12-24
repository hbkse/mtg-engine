use crate::helpers::*;
use crate::ids::RETURN_FROM_EXTINCTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Return from Extinction: Choose one —
// • Return target creature card from your graveyard to your hand.
// • Return two target creature cards that share a creature type from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let card = || TargetSpec::object(creature_card_in_your_graveyard());
    CardDefinition::sorcery(RETURN_FROM_EXTINCTION, "Return from Extinction", "{1}{B}").modal(vec![
        (vec![card()], Effect::ReturnToHand(Objects::Target(0))),
        // Rule 601.2c: one instance of "target" taking two cards that share a
        // creature type (205.3m).
        (
            vec![
                card().together(Together::Share(SharedQuality::CreatureType)),
                card(),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
