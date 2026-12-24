use crate::helpers::*;
use crate::ids::VISIONS_OF_RUIN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Visions of Ruin: Each opponent sacrifices an artifact. For each artifact sacrificed this way, you create a Treasure token.
// Flashback {8}{R}{R}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VISIONS_OF_RUIN, "Visions of Ruin", "{3}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::permanent().with_type(CardType::Artifact),
                    count: Amount::Fixed(1),
                }
                .named("sacrificed"),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("mic", token_ids::TREASURE),
                    Amount::named("sacrificed"),
                ),
            ]),
        )
        // Rules 601.2f / 118.7a.
        .with_ability(Ability::flashback("{8}{R}{R}"))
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
