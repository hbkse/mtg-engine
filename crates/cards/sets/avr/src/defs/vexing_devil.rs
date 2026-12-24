use crate::ids::VEXING_DEVIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vexing Devil: When this creature enters, any opponent may have it deal 4 damage to them. If a player does, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEXING_DEVIL, "Vexing Devil", "{R}", &["Devil"], 4, 3).with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::ChosenBy {
                chooser: PlayerRef::ThatPlayer,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ThatPlayer),
                            amount: Amount::Fixed(4),
                        },
                        Effect::sacrifice(Objects::This),
                    ])),
                }),
            }),
        })
        .with_text("When this creature enters, any opponent may have it deal 4 damage to them. If a player does, sacrifice this creature."),
    )
}
