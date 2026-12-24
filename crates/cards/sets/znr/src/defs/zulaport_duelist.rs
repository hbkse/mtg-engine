use crate::ids::ZULAPORT_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Zulaport Duelist: Flash
// When this creature enters, up to one target creature gets -2/-0 until end of turn. Its controller mills two cards. (They put the top two cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZULAPORT_DUELIST,
        "Zulaport Duelist",
        "{U}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::pump(0, -2, 0),
                Effect::Mill {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("When this creature enters, up to one target creature gets -2/-0 until end of turn. Its controller mills two cards."),
    )
}
