use crate::ids::MOGISS_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Mogis's Marauder: When this creature enters, up to X target creatures each gain intimidate and haste until end of turn, where X is your devotion to black. (A creature with intimidate can't be blocked except by artifact creatures and/or creatures that share a color with it. Each {B} in the mana costs of permanents you control counts toward your devotion to black.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOGISS_MARAUDER,
        "Mogis's Marauder",
        "{2}{B}",
        &["Human", "Berserker"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            // Rule 601.2c / 603.3d: X is your devotion as the ability is put on the stack.
            vec![TargetSpec::creature().up_to(Amount::Devotion(vec![Color::Black]))],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::EachTarget, Keyword::Intimidate),
                Effect::gain_keyword(Objects::EachTarget, Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, up to X target creatures each gain intimidate and haste until end of turn, where X is your devotion to black."),
    )
}
