use crate::ids::FEVERED_SUSPICION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fevered Suspicion: Each opponent exiles cards from the top of their library until they exile a nonland card. You may cast any number of spells from among those nonland cards without paying their mana costs.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEVERED_SUSPICION, "Fevered Suspicion", "{6}{B}{R}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![],
            // Rules 701.13a / 608.2g.
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::EachOpponent,
                    until: ExileUntil::Matching(
                        ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    ),
                    with_source: false,
                }
                .named("exiled"),
                Effect::CastAnyNumber {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .not_type(CardType::Land)
                            .among(Objects::named("exiled")),
                    ),
                    free: true,
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: None,
                },
            ]),
        )
}
