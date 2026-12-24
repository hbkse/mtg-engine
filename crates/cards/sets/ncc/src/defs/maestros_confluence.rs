use crate::helpers::*;
use crate::ids::MAESTROS_CONFLUENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maestros Confluence: Choose three. You may choose the same mode more than once.
// • Return target monocolored instant or sorcery card from your graveyard to your hand.
// • Target creature gets -3/-3 until end of turn.
// • Goad each creature target player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAESTROS_CONFLUENCE, "Maestros Confluence", "{3}{U}{B}{R}")
        .modal_choose(
            3,
            true,
            vec![
                (
                    vec![TargetSpec::object(
                        instant_or_sorcery_in_your_graveyard().monocolored(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (vec![TargetSpec::creature()], Effect::pump(0, -3, -3)),
                (
                    vec![TargetSpec::player()],
                    Effect::goad(Objects::Matching(
                        ObjectFilter::creature().controlled_by_target(0),
                    )),
                ),
            ],
        )
}
