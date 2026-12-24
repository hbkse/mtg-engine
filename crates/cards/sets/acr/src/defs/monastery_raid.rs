use crate::helpers::*;
use crate::ids::MONASTERY_RAID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};

// Monastery Raid: Freerunning {X}{R} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Exile the top two cards of your library. If this spell's freerunning cost was paid, exile the top X cards of your library instead. You may play the exiled cards until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MONASTERY_RAID, "Monastery Raid", "{2}{R}")
        .with_ability(Ability::freerunning("{X}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::IfElse {
                        condition: Box::new(Condition::freerunning_cost_paid()),
                        then: Box::new(Amount::X),
                        otherwise: Box::new(Amount::Fixed(2)),
                    }),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
}
