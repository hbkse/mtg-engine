use crate::ids::WORLD_QUELLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// World Queller: At the beginning of your upkeep, you may choose a card type. If you do, each player sacrifices a permanent of their choice of that type.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WORLD_QUELLER, "World Queller", "{3}{W}{W}", &["Avatar"], 4, 4).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseCardType,
                    // Rule 101.4 (ruling): each player chooses in turn
                    // order, then all of them are sacrificed at once.
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachPlayer,
                        filter: ObjectFilter::permanent().chosen_card_type(),
                        count: Amount::Fixed(1),
                    },
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may choose a card type. If you do, each player sacrifices a permanent of their choice of that type."),
    )
}
