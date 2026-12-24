use crate::ids::CRYPT_INCURSION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crypt Incursion: Exile all creature cards from target player's graveyard. You gain 3 life for each card exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRYPT_INCURSION, "Crypt Incursion", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .controlled_by_target(0),
            ))
            .named("exiled"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::named("exiled")), 3),
            },
        ]),
    )
}
