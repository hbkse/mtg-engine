use crate::ids::LOKI_GOD_OF_LIES;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Loki, God of Lies: Whenever you cast a spell that targets only a single creature, gain control of that creature until end of turn. If it's your turn, untap that creature and it gains haste until end of turn.
pub fn card() -> CardDefinition {
    // The one creature the spell targets.
    let it = || Objects::TargetsOf(Box::new(Objects::Triggering));
    CardDefinition::creature(
        LOKI_GOD_OF_LIES,
        "Loki, God of Lies",
        "{1}{R}{R}",
        &["God", "Sorcerer", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 115.9c.
            Trigger::you_cast(ObjectFilter::spell().targets_only(ObjectFilter::creature())),
            vec![],
            Effect::seq(vec![
                Effect::GainControl {
                    what: it(),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::when(
                    Condition::YourTurn,
                    Effect::seq(vec![Effect::Untap(it()), Effect::gain_keyword(it(), Haste)]),
                ),
            ]),
        )
        .with_text("Whenever you cast a spell that targets only a single creature, gain control of that creature until end of turn. If it's your turn, untap that creature and it gains haste until end of turn."),
    )
}
