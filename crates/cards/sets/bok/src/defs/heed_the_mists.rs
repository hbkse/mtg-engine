use crate::ids::HEED_THE_MISTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Heed the Mists: Mill a card, then draw cards equal to the milled card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEED_THE_MISTS, "Heed the Mists", "{3}{U}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }
                .named("milled"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Aggregate {
                        over: Objects::named("milled"),
                        what: Aggregate::TotalManaValue,
                    },
                },
            ]),
        )
}
