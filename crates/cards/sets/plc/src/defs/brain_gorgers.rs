use crate::ids::BRAIN_GORGERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Brain Gorgers: When you cast this spell, any player may sacrifice a creature of their choice. If a player does, counter Brain Gorgers.
// Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAIN_GORGERS, "Brain Gorgers", "{3}{B}", &["Zombie"], 4, 2)
        .with_ability(
            // Starting with you, each player in turn may sacrifice; once a
            // player has, the spell is countered but the rest are still
            // offered it (ruling).
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::Sacrifice {
                            filter: ObjectFilter::creature().controlled_by_that_player(),
                        },
                        then: Some(Box::new(Effect::counter(Objects::Triggering))),
                        otherwise: None,
                    }),
                },
            )
            .with_text("When you cast this spell, any player may sacrifice a creature of their choice. If a player does, counter Brain Gorgers."),
        )
        .with_ability(Ability::madness("{1}{B}"))
}
