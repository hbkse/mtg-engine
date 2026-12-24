use crate::ids::WITCH_ENGINE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Witch Engine: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// {T}: Add {B}{B}{B}{B}. Target opponent gains control of this creature. (Activate only as an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WITCH_ENGINE, "Witch Engine", "{5}{B}", &["Horror"], 4, 4)
        .with_keywords(&[Keyword::Swampwalk])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::Black; 4])),
                    Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::Target(0),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("{T}: Add {B}{B}{B}{B}. Target opponent gains control of this creature."),
        )
}
