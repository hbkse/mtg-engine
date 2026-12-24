use crate::helpers::*;
use crate::ids::VISIONS_OF_GLORY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Visions of Glory: Create a 1/1 white Human creature token for each creature you control.
// Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VISIONS_OF_GLORY, "Visions of Glory", "{4}{W}")
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("mic", token_ids::HUMAN_1_1_WHITE),
                count(creatures_you_control()),
            ),
        )
        // Rules 601.2f / 118.7a.
        .with_ability(Ability::flashback("{8}{W}{W}"))
        .with_ability(Ability::CostsLessBy(Amount::IfElse {
            condition: Box::new(Condition::AlternativeCostPaid(AlternativeCost::Flashback)),
            then: Box::new(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::commander_in_play_or_command_zone(
                    ControllerFilter::You,
                )),
                what: Aggregate::GreatestManaValue,
            }),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
}
