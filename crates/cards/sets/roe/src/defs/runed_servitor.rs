use crate::ids::RUNED_SERVITOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Runed Servitor: When this creature dies, each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNED_SERVITOR,
        "Runed Servitor",
        "{2}",
        &["Construct"],
        2,
        2,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("When this creature dies, each player draws a card."),
    )
}
