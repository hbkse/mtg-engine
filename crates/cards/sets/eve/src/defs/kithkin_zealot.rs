use crate::helpers::*;
use crate::ids::KITHKIN_ZEALOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Kithkin Zealot: When this creature enters, you gain 1 life for each black and/or red permanent target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITHKIN_ZEALOT, "Kithkin Zealot", "{1}{W}", &["Kithkin", "Cleric"], 1, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                // Each permanent counts once, however many colors it has.
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(
                        ObjectFilter::permanent()
                            .color(Color::Black)
                            .color(Color::Red)
                            .controlled_by_target(0),
                    ),
                },
            )
            .with_text("When this creature enters, you gain 1 life for each black and/or red permanent target opponent controls."),
        )
}
