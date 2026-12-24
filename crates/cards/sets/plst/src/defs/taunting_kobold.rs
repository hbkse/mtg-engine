use crate::helpers::*;
use crate::ids::TAUNTING_KOBOLD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Taunting Kobold: Haste
// Whenever this creature attacks, goad target creature an opponent controls. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAUNTING_KOBOLD, "Taunting Kobold", "{R}", &["Kobold"], 0, 1)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::goad(Objects::Target(0)),
            )
            .with_text(
                "Whenever this creature attacks, goad target creature an opponent controls.",
            ),
        )
}
