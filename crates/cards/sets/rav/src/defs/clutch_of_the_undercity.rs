use crate::helpers::*;
use crate::ids::CLUTCH_OF_THE_UNDERCITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Clutch of the Undercity: Return target permanent to its owner's hand. Its controller loses 3 life.
// Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        CLUTCH_OF_THE_UNDERCITY,
        "Clutch of the Undercity",
        "{1}{U}{U}{B}",
    )
    .spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            lose(3, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
    .with_ability(Ability::transmute("{1}{U}{B}"))
}
