use crate::helpers::*;
use crate::ids::SONG_OF_FREYALISE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Song of Freyalise: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Until your next turn, creatures you control gain "{T}: Add one mana of any color."
// III — Put a +1/+1 counter on each creature you control. Those creatures gain vigilance, trample, and indestructible until end of turn.
pub fn card() -> CardDefinition {
    let yours = || Objects::Matching(creatures_you_control());
    CardDefinition::saga(SONG_OF_FREYALISE, "Song of Freyalise", "{1}{G}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                // Rules 611.2c / 611.2a: only the creatures you control as it resolves.
                Effect::UntilYourNextTurn(Box::new(Effect::Continuous {
                    what: yours(),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::mana_ability(
                        vec![Cost::Tap],
                        Effect::produce(ManaProduce::Choice {
                            options: all_colors(),
                            count: 1,
                        }),
                    ))),
                    until_end_of_turn: true,
                })),
            )
            .with_text("I, II — Until your next turn, creatures you control gain \"{T}: Add one mana of any color.\""),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    plus_one_counter(yours()),
                    Effect::gain_keyword(yours(), Keyword::Vigilance),
                    Effect::gain_keyword(yours(), Keyword::Trample),
                    Effect::gain_keyword(yours(), Keyword::Indestructible),
                ]),
            )
            .with_text("III — Put a +1/+1 counter on each creature you control. Those creatures gain vigilance, trample, and indestructible until end of turn."),
        )
}
