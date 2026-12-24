use crate::helpers::*;
use crate::ids::KNACKSAW_CLIQUE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Knacksaw Clique: Flying
// {1}{U}, {Q}: Target opponent exiles the top card of their library. Until end of turn, you may play that card. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNACKSAW_CLIQUE,
        "Knacksaw Clique",
        "{3}{U}",
        &["Faerie", "Rogue"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Untap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("{1}{U}, {Q}: Target opponent exiles the top card of their library. Until end of turn, you may play that card."),
    )
}
