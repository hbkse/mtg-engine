use crate::ids::HUMBLE_DEFECTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Humble Defector: {T}: Draw two cards. Target opponent gains control of this creature. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUMBLE_DEFECTOR, "Humble Defector", "{1}{R}", &["Human", "Rogue"], 2, 1)
    .with_ability(Ability::Activated(ActivatedAbility {
        condition: Some(Condition::YourTurn),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                },
            ]),
        )
    })
    .with_text("{T}: Draw two cards. Target opponent gains control of this creature. Activate only during your turn."))
}
