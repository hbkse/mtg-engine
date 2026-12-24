use crate::ids::DESTROY_THE_EVIDENCE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Destroy the Evidence: Destroy target land. Its controller reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESTROY_THE_EVIDENCE, "Destroy the Evidence", "{4}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::RevealUntil {
                player: PlayerRef::ControllerOfTarget(0),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                destination: CardDestination::Graveyard,
                rest: RestDestination::Graveyard,
                count: None,
                choose: None,
            },
        ]),
    )
}
