use crate::helpers::*;
use crate::ids::WANDER_IN_DEATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wander in Death: Return up to two target creature cards from your graveyard to your hand.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WANDER_IN_DEATH, "Wander in Death", "{2}{B}")
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_ability(Ability::cycling("{2}"))
}
