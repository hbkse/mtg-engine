use crate::helpers::*;
use crate::ids::COERCED_CONFESSION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Coerced Confession: Target player mills four cards. You draw a card for each creature card put into their graveyard this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COERCED_CONFESSION, "Coerced Confession", "{4}{U/B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            }
            .named("milled"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .among(Objects::named("milled")),
                ),
            },
        ]),
    )
}
