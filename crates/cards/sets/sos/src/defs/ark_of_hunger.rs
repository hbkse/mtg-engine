use crate::helpers::*;
use crate::ids::ARK_OF_HUNGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Ark of Hunger: Whenever one or more cards leave your graveyard, this artifact deals 1 damage to each opponent and you gain 1 life.
// {T}: Mill a card. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARK_OF_HUNGER, "Ark of Hunger", "{2}{R}{W}")
        .with_ability(
            Ability::triggered(
                cards_leave_your_graveyard(),
                vec![],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(1),
                    },
                    Effect::gain_life(1),
                ]),
            )
            .with_text("Whenever one or more cards leave your graveyard, this artifact deals 1 damage to each opponent and you gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    }.named("milled"),
                    Effect::MayPlay {
                        what: Objects::named("milled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("{T}: Mill a card. You may play that card this turn."),
        )
}
