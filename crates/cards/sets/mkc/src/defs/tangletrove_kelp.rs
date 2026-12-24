use crate::helpers::clue_draw;
use crate::ids::TANGLETROVE_KELP;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Tangletrove Kelp: Ward {2}
// At the beginning of each combat, other Clues you control become 6/6 Plant creatures in addition to their other types until end of turn.
// {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    let other_clues = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Clue")
                .you_control()
                .other(),
        )
    };
    CardDefinition::creature(
        TANGLETROVE_KELP,
        "Tangletrove Kelp",
        "{5}{U}{U}",
        &["Clue", "Plant"],
        6,
        6,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::seq(vec![
                // Rule 205.1b: in addition to their other types.
                Effect::until_end_of_turn(
                    other_clues(),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Plant".to_string()],
                        ..Default::default()
                    }),
                ),
                Effect::set_base_power_toughness(
                    other_clues(),
                    Amount::Fixed(6),
                    Amount::Fixed(6),
                    true,
                ),
            ]),
        )
        .with_text("At the beginning of each combat, other Clues you control become 6/6 Plant creatures in addition to their other types until end of turn."),
    )
    .with_ability(clue_draw("creature"))
}
