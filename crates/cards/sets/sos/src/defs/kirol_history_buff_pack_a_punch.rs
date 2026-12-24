use crate::helpers::*;
use crate::ids::KIROL_HISTORY_BUFF_PACK_A_PUNCH;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Kirol, History Buff: Whenever one or more cards leave your graveyard, Kirol becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Pack a Punch: Mill a card. Put two +1/+1 counters on target creature. It gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIROL_HISTORY_BUFF_PACK_A_PUNCH,
        "Kirol, History Buff",
        "{R}{W}",
        &["Vampire", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            cards_leave_your_graveyard(),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("Whenever one or more cards leave your graveyard, Kirol becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(KIROL_HISTORY_BUFF_PACK_A_PUNCH, "Pack a Punch", "{1}{R}{W}")
            .spell(
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(2),
                    },
                    Effect::gain_keyword(Objects::Target(0), Trample),
                ]),
            ),
    )
}
