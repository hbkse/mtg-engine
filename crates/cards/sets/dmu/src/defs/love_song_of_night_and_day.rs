use crate::helpers::*;
use crate::ids::LOVE_SONG_OF_NIGHT_AND_DAY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Love Song of Night and Day: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I — You and target opponent each draw two cards.
// II — Create a 1/1 white Bird creature token with flying.
// III — Put a +1/+1 counter on each of up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        LOVE_SONG_OF_NIGHT_AND_DAY,
        "Love Song of Night and Day",
        "{2}{W}",
    )
    .with_ability(Ability::read_ahead())
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("I — You and target opponent each draw two cards."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("dmu", token_ids::BIRD_1_1_WHITE)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("II — Create a 1/1 white Bird creature token with flying."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("III — Put a +1/+1 counter on each of up to two target creatures."),
    )
}
