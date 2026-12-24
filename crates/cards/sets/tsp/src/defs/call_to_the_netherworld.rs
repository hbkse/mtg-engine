use crate::ids::CALL_TO_THE_NETHERWORLD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Call to the Netherworld: Return target black creature card from your graveyard to your hand.
// Madness {0} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_TO_THE_NETHERWORLD, "Call to the Netherworld", "{B}")
        .with_ability(Ability::madness("{0}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature)
                    .color(Color::Black),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
