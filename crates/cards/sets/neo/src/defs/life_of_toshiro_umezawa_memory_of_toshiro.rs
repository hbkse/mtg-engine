use crate::helpers::*;
use crate::ids::LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::TargetSpec;

// Life of Toshiro Umezawa: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Choose one —
// • Target creature gets +2/+2 until end of turn.
// • Target creature gets -1/-1 until end of turn.
// • You gain 2 life.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Memory of Toshiro: {T}, Pay 1 life: Add {B}. Spend this mana only to cast an instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO,
        "Life of Toshiro Umezawa",
        "{1}{B}",
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::Chapter(vec![1, 2]),
            None,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
                (vec![TargetSpec::creature()], Effect::pump(0, -1, -1)),
                (vec![], Effect::gain_life(2)),
            ],
            false,
        )
        .with_text("I, II — Choose one —\n• Target creature gets +2/+2 until end of turn.\n• Target creature gets -1/-1 until end of turn.\n• You gain 2 life."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            LIFE_OF_TOSHIRO_UMEZAWA_MEMORY_OF_TOSHIRO,
            "Memory of Toshiro",
            "",
            &["Human", "Samurai"],
            2,
            3,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Black])
        .with_ability(instant_or_sorcery_mana(
            vec![Cost::Tap, Cost::PayLife(1)],
            ManaProduce::Fixed(vec![ManaType::Black]),
        )),
    )
}
