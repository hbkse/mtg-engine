use crate::helpers::*;
use crate::ids::TASHA_YAR_OUT_OF_TIME;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};

// Tasha Yar, Out of Time: Haste
// When Tasha Yar dies, exile the top card of your library. Until the end of your next turn, you may play that card.
// {2}{R}, Exile this card from your graveyard: Create a token that's a copy of this card. Sacrifice it at the beginning of the next end step. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TASHA_YAR_OUT_OF_TIME,
        "Tasha Yar, Out of Time",
        "{1}{R}",
        &["Human", "Officer"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("When Tasha Yar dies, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
    .with_ability(
        from_graveyard(
            vec![mana("{2}{R}"), Cost::ExileThis],
            vec![],
            Effect::seq(vec![
                token_copy(Objects::This, CopyExceptions::default()).named("created"),
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
            true,
        )
        .with_text("{2}{R}, Exile this card from your graveyard: Create a token that's a copy of this card. Sacrifice it at the beginning of the next end step. Activate only as a sorcery."),
    )
}
