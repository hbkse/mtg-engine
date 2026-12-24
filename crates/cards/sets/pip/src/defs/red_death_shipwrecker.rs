use crate::ids::RED_DEATH_SHIPWRECKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Red Death, Shipwrecker: Alluring Eyes — {T}: Goad target creature an opponent controls. That player draws a card. You add {R}. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RED_DEATH_SHIPWRECKER, "Red Death, Shipwrecker", "{U}{R}", &["Crab", "Mutant"], 1, 3)
        .legendary()
        .with_ability(
            // Rule 605.1a: it has a target, so it isn't a mana ability.
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    Effect::goad(Objects::Target(0)),
                    Effect::DrawCards {
                        player: PlayerRef::ControllerOfTarget(0),
                        count: Amount::Fixed(1),
                    },
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
                ]),
            )
            .with_text("Alluring Eyes — {T}: Goad target creature an opponent controls. That player draws a card. You add {R}."),
        )
}
