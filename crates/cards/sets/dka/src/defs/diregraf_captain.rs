use crate::helpers::*;
use crate::ids::DIREGRAF_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Diregraf Captain: Deathtouch
// Other Zombie creatures you control get +1/+1.
// Whenever another Zombie you control dies, target opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIREGRAF_CAPTAIN,
        "Diregraf Captain",
        "{1}{U}{B}",
        &["Zombie", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::anthem(
        creatures_you_control().other().subtype("Zombie"),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .you_control()
                    .other()
                    .subtype("Zombie"),
            ),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever another Zombie you control dies, target opponent loses 1 life."),
    )
}
