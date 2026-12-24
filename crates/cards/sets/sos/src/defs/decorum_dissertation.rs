use crate::ids::DECORUM_DISSERTATION;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Decorum Dissertation: Target player draws two cards and loses 2 life.
// Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a copy of it from exile without paying its mana cost at the beginning of each of your first main phases.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECORUM_DISSERTATION, "Decorum Dissertation", "{3}{B}{B}")
        .with_subtypes(&["Lesson"])
        .with_keywords(&[Paradigm])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
}
