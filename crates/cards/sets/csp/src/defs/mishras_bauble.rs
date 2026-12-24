use crate::ids::MISHRAS_BAUBLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Mishra's Bauble: {T}, Sacrifice this artifact: Look at the top card of target player's library. Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MISHRAS_BAUBLE, "Mishra's Bauble", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::LookAt {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Fixed(1)),
                    },
                    player: PlayerRef::Controller,
                },
                Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
            ]),
        )
        .with_text("{T}, Sacrifice this artifact: Look at the top card of target player's library. Draw a card at the beginning of the next turn's upkeep."),
    )
}
