use crate::ids::HIDDEN_DRAGONSLAYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hidden Dragonslayer: Lifelink
// Megamorph {2}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, destroy target creature with power 4 or greater an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIDDEN_DRAGONSLAYER,
        "Hidden Dragonslayer",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::megamorph("{2}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls().min_power(4),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature is turned face up, destroy target creature with power 4 or greater an opponent controls."),
    )
}
