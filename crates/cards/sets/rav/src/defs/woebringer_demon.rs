use crate::helpers::*;
use crate::ids::WOEBRINGER_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Woebringer Demon: Flying
// At the beginning of each player's upkeep, that player sacrifices a creature of their choice. If the player can't, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOEBRINGER_DEMON,
        "Woebringer Demon",
        "{3}{B}{B}",
        &["Demon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::if_else(
                mtg_engine_core::effect::Condition::AmountAtLeast {
                    amount: count(ObjectFilter::creature().triggering_player_controls()),
                    n: 1,
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                Effect::Sacrifice {
                    what: Objects::This,
                    player: None,
                },
            ),
        )
        .with_text("At the beginning of each player's upkeep, that player sacrifices a creature of their choice. If the player can't, sacrifice this creature."),
    )
}
