use crate::helpers::*;
use crate::ids::SIFA_GRENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sifa Grent: Whenever a creature dies, target opponent loses 1 life and you gain 1 life.
// +1: Goad up to two target creatures.
// −6: Each opponent exiles the top two cards of their library. Until end of turn, you may play those cards without paying their mana costs.
// Sifa Grent can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SIFA_GRENT, "Sifa Grent", "{3}{B}{R}", "Sifa", 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
            )
            .with_text("Whenever a creature dies, target opponent loses 1 life and you gain 1 life."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                Effect::goad(Objects::EachTarget),
            )
            .with_text("+1: Goad up to two target creatures."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::EachOpponent,
                        count: Box::new(Amount::Fixed(2)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: true,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("−6: Each opponent exiles the top two cards of their library. Until end of turn, you may play those cards without paying their mana costs."),
        )
}
