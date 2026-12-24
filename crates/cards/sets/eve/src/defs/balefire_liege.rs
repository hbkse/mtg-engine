use crate::helpers::*;
use crate::ids::BALEFIRE_LIEGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Balefire Liege: Other red creatures you control get +1/+1.
// Other white creatures you control get +1/+1.
// Whenever you cast a red spell, this creature deals 3 damage to target player or planeswalker.
// Whenever you cast a white spell, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALEFIRE_LIEGE,
        "Balefire Liege",
        "{2}{R/W}{R/W}{R/W}",
        &["Spirit", "Horror"],
        2,
        4,
    )
        .with_ability(Ability::anthem(
            creatures_you_control().color(Color::Red).other(),
            1,
            1,
        ))
        .with_ability(Ability::anthem(
            creatures_you_control().color(Color::White).other(),
            1,
            1,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Red)),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(3, 0),
            )
            .with_text("Whenever you cast a red spell, this creature deals 3 damage to target player or planeswalker."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().color(Color::White)),
                vec![],
                Effect::gain_life(3),
            )
            .with_text("Whenever you cast a white spell, you gain 3 life."),
        )
}
