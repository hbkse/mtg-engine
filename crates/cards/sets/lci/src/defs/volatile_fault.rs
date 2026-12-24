use crate::helpers::*;
use crate::ids::VOLATILE_FAULT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volatile Fault: {T}: Add {C}.
// {1}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. That player may search their library for a basic land card, put it onto the battlefield, then shuffle. You create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::land(VOLATILE_FAULT, "Volatile Fault")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic)
                        .opponent_controls(),
                )],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    // Rule 701.23a: that player searches their own library,
                    // if they choose to.
                    Effect::ForEachPlayer {
                        players: PlayerRef::ControllerOfTarget(0),
                        effect: Box::new(Effect::Optional {
                            effect: Box::new(Effect::search_library(
                                ObjectFilter::basic_land_card_in_library(),
                                1,
                                CardDestination::Battlefield,
                            )),
                        }),
                    },
                    Effect::create_tokens(token("lci", token_ids::TREASURE), 1),
                ]),
            )
            .with_text("{1}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. That player may search their library for a basic land card, put it onto the battlefield, then shuffle. You create a Treasure token."),
        )
}
