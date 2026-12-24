use crate::helpers::*;
use crate::ids::ARCHON_OF_CRUELTY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Archon of Cruelty: Flying
// Whenever this creature enters or attacks, target opponent sacrifices a creature or planeswalker of their choice, discards a card, and loses 3 life. You draw a card and gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHON_OF_CRUELTY, "Archon of Cruelty", "{6}{B}{B}", &["Archon"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::opponent()],
                // Rule 608.2c: in the order written.
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Target(0),
                        filter: creature_or_planeswalker(),
                        count: Amount::Fixed(1),
                    },
                    discard_for(1, PlayerRef::Target(0)),
                    lose(3, PlayerRef::Target(0)),
                    Effect::draw(1),
                    Effect::gain_life(3),
                ]),
            )
            .with_text("Whenever this creature enters or attacks, target opponent sacrifices a creature or planeswalker of their choice, discards a card, and loses 3 life. You draw a card and gain 3 life."),
        )
}
