use crate::ids::MASSACRE_GIRL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Massacre Girl: Menace
// When Massacre Girl enters, each other creature gets -1/-1 until end of turn. Whenever a creature dies this turn, each creature other than Massacre Girl gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASSACRE_GIRL, "Massacre Girl", "{3}{B}{B}", &["Human", "Assassin"], 4, 4).legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().other()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(ObjectFilter::creature()))),
                    Effect::Pump {
                        what: Objects::Matching(ObjectFilter::creature().other()),
                        power: Amount::Fixed(-1),
                        toughness: Amount::Fixed(-1),
                    },
                ),
            ]))
            .with_text("When Massacre Girl enters, each other creature gets -1/-1 until end of turn. Whenever a creature dies this turn, each creature other than Massacre Girl gets -1/-1 until end of turn."),
        )
}
