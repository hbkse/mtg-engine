use crate::ids::MINDEYE_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mindeye Drake: Flying
// When this creature dies, target player mills five cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDEYE_DRAKE, "Mindeye Drake", "{4}{U}", &["Drake"], 2, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(5),
                },
            )
            .with_text("When this creature dies, target player mills five cards."),
        )
}
