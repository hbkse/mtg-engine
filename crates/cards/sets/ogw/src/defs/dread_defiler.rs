use crate::helpers::*;
use crate::ids::DREAD_DEFILER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Dread Defiler: Devoid (This card has no color.)
// {3}{C}, Exile a creature card from your graveyard: Target opponent loses life equal to the exiled card's power. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAD_DEFILER, "Dread Defiler", "{6}{B}", &["Eldrazi"], 6, 8)
        .devoid()
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}{C}"),
                    Cost::ExileMatching(creature_card_in_your_graveyard()),
                ],
                vec![TargetSpec::opponent()],
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::ExiledForCost,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{3}{C}, Exile a creature card from your graveyard: Target opponent loses life equal to the exiled card's power. ({C} represents colorless mana.)"),
        )
}
