use crate::helpers::*;
use crate::ids::THE_RUINOUS_POWERS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, That};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// The Ruinous Powers: At the beginning of your upkeep, choose an opponent at random. Exile the top card of that player's library. Until end of turn, you may play that card and you may spend mana as though it were mana of any color to cast it. When you cast a spell this way, its owner loses life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THE_RUINOUS_POWERS, "The Ruinous Powers", "{2}{B}{R}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                // Two players: the one opponent is the one at random.
                Effect::exile(Objects::TopOfLibrary { of: PlayerRef::EachOpponent, count: Box::new(Amount::Fixed(1)) }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms { any_color: true, ..Default::default() },
                },
                // Rules 603.7c / 400.7g-h: the spell that card becomes.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                        Who::You,
                        ObjectFilter::spell().among(Objects::named("exiled")),
                    ))),
                    Effect::LoseLife {
                        player: PlayerRef::OwnerOf(That::Triggering),
                        amount: that_spells_mana_value(),
                    },
                )
                .this_turn(),
            ]),
        )
        .with_text("At the beginning of your upkeep, choose an opponent at random. Exile the top card of that player's library. Until end of turn, you may play that card and you may spend mana as though it were mana of any color to cast it. When you cast a spell this way, its owner loses life equal to its mana value."),
    )
}
