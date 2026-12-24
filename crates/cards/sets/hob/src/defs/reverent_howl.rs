use crate::ids::REVERENT_HOWL;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Reverent Howl: Choose one —
// • Target player draws two cards and loses 2 life.
// • Target creature gets +2/+2 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVERENT_HOWL, "Reverent Howl", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
            ]),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
            ]),
        ),
    ])
}
