use crate::helpers::*;
use crate::ids::STRIDING_SHOTCALLER_RUN_THE_PLAY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Striding Shotcaller: Reach
// Whenever one or more creatures you control deal combat damage to a player, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Run the Play: Put a +1/+1 counter on each of up to X target creatures. Those creatures gain flying until end of turn. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRIDING_SHOTCALLER_RUN_THE_PLAY,
        "Striding Shotcaller",
        "{G}{U}",
        &["Troll", "Druid"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(STRIDING_SHOTCALLER_RUN_THE_PLAY, "Run the Play", "{X}{G}{U}")
            .spell(
                vec![TargetSpec::creature().up_to_x()],
                Effect::seq(vec![
                    put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 1),
                    Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
                    Effect::draw(1),
                ]),
            ),
    )
}
