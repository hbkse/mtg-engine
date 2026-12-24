use crate::ids::GRAVELIGHTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gravelighter: Flying
// When this creature enters, draw a card if a creature died this turn. Otherwise, each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVELIGHTER, "Gravelighter", "{2}{B}", &["Spirit"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::if_else(
                    Condition::creature_died_this_turn(),
                    Effect::draw(1),
                    Effect::PlayerSacrifices {
                        // Rule 101.4: each player chooses in turn order, then all of them
                        // are sacrificed at once.
                        player: PlayerRef::EachPlayer,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                ),
            )
            .with_text("When this creature enters, draw a card if a creature died this turn. Otherwise, each player sacrifices a creature of their choice."),
        )
}
