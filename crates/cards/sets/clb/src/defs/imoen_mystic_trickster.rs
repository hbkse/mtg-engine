use crate::ids::IMOEN_MYSTIC_TRICKSTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Imoen, Mystic Trickster: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// At the beginning of your end step, if you have the initiative, draw a card. Draw another card if you've completed a dungeon.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMOEN_MYSTIC_TRICKSTER, "Imoen, Mystic Trickster", "{2}{U}", &["Human", "Rogue", "Wizard"], 2, 3)
        .legendary()
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::you_have_the_initiative(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(Condition::completed_dungeon(None), Effect::draw(1)),
                ]),
            )
            .with_text("At the beginning of your end step, if you have the initiative, draw a card. Draw another card if you've completed a dungeon."),
        )
        .with_keywords(&[Keyword::ChooseABackground])
}
