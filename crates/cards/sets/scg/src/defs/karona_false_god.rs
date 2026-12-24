use crate::ids::KARONA_FALSE_GOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::*;

// Karona, False God: Haste
// At the beginning of each player's upkeep, that player untaps Karona and gains control of it.
// Whenever Karona attacks, creatures of the creature type of your choice get +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARONA_FALSE_GOD,
        "Karona, False God",
        "{1}{W}{U}{B}{R}{G}",
        &["Avatar"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::performed_by(PlayerRef::Triggering, Effect::Untap(Objects::This)),
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Triggering,
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("At the beginning of each player's upkeep, that player untaps Karona and gains control of it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::pump(
                    Objects::Matching(ObjectFilter::creature().chosen_type()),
                    3,
                    3,
                ),
            ]),
        )
        .with_text("Whenever Karona attacks, creatures of the creature type of your choice get +3/+3 until end of turn."),
    )
}
