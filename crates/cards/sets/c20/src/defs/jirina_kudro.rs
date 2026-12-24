use crate::helpers::*;
use crate::ids::JIRINA_KUDRO;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Jirina Kudro: When Jirina Kudro enters, create a 1/1 white Human Soldier creature token for each time you've cast a commander from the command zone this game.
// Other Humans you control get +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JIRINA_KUDRO,
        "Jirina Kudro",
        "{1}{R}{W}{B}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("c20", token_ids::HUMAN_SOLDIER_1_1_WHITE),
                // Rules 903.3 / 903.8: any commander, whoever owns it; this
                // casting of Jirina counts (ruling).
                Amount::CountEvents {
                    event: EventFilter::cast(Who::You, ObjectFilter::spell().commander())
                        .from(FilterZone::Command),
                    window: Window::ThisGame,
                },
            ),
        )
        .with_text("When Jirina Kudro enters, create a 1/1 white Human Soldier creature token for each time you've cast a commander from the command zone this game."),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Human")
            .other(),
        2,
        0,
    ))
}
