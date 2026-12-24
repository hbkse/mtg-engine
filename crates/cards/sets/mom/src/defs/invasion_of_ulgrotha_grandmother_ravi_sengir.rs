use crate::helpers::*;
use crate::ids::INVASION_OF_ULGROTHA_GRANDMOTHER_RAVI_SENGIR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of Ulgrotha: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, it deals 3 damage to any other target and you gain 3 life.
// // Grandmother Ravi Sengir: Flying
// Whenever a creature an opponent controls dies, put a +1/+1 counter on Grandmother Ravi Sengir and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_ULGROTHA_GRANDMOTHER_RAVI_SENGIR,
        "Invasion of Ulgrotha",
        "{4}{B}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(3),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(3),
                },
            ]),
        )
        .with_text("When this Siege enters, it deals 3 damage to any other target and you gain 3 life."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_ULGROTHA_GRANDMOTHER_RAVI_SENGIR,
            "Grandmother Ravi Sengir",
            "",
            &["Human", "Wizard"],
            3,
            3,
        )
        .legendary()
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(opponents_creature()),
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(1),
                    Effect::gain_life(1),
                ]),
            )
            .with_text("Whenever a creature an opponent controls dies, put a +1/+1 counter on Grandmother Ravi Sengir and you gain 1 life."),
        ),
    )
}
