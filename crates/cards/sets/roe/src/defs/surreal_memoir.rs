use crate::ids::SURREAL_MEMOIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Surreal Memoir: Return an instant card at random from your graveyard to your hand.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    let instants = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Instant)
    };
    CardDefinition::sorcery(SURREAL_MEMOIR, "Surreal Memoir", "{3}{R}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(instants()),
                    filter: instants(),
                    count: 1,
                }
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
}
