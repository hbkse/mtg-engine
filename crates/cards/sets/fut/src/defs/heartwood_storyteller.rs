use crate::helpers::*;
use crate::ids::HEARTWOOD_STORYTELLER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Heartwood Storyteller: Whenever a player casts a noncreature spell, each of that player's opponents may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTWOOD_STORYTELLER,
        "Heartwood Storyteller",
        "{1}{G}{G}",
        &["Treefolk"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, noncreature_spell()),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOtherThanTriggering,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: Amount::Fixed(1),
                        }),
                    }),
                }),
            },
        )
        .with_text("Whenever a player casts a noncreature spell, each of that player's opponents may draw a card."),
    )
}
