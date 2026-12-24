use crate::helpers::*;
use crate::ids::GALADRIEL_LIGHT_OF_VALINOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;

// Galadriel, Light of Valinor: Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this turn —
// • Add {G}{G}{G}.
// • Put a +1/+1 counter on each creature you control.
// • Scry 2, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALADRIEL_LIGHT_OF_VALINOR,
        "Galadriel, Light of Valinor",
        "{2}{G}{W}{U}",
        &["Elf", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            another_creature_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; 3])),
                ),
                (
                    vec![],
                    plus_one_counter_on(Objects::Matching(creatures_you_control())),
                ),
                (vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(1)])),
            ],
            false,
        )
        .modes_once_each_turn()
        .with_text("Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this turn —\n• Add {G}{G}{G}.\n• Put a +1/+1 counter on each creature you control.\n• Scry 2, then draw a card."),
    )
}
