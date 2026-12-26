use crate::ids::FLOTSAM_JETSAM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Flotsam // Jetsam
// Flotsam ({1}{G/U}, Instant): Mill three cards. Investigate.
// Jetsam ({4}{U/B}{U/B}, Sorcery): Each opponent mills three cards, then you may cast a spell from each opponent's graveyard without paying its mana cost. If a spell cast this way would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    let id = FLOTSAM_JETSAM;
    // Rules 709.1 / 709.3b: a split card, each half with its own type line.
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Flotsam", "{1}{G/U}").spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::investigate(),
            ]),
        ),
        CardDefinition::sorcery(id, "Jetsam", "{4}{U/B}{U/B}").spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(3),
                },
                // Rule 608.2g: for each opponent, the caster may cast a
                // card in that player's graveyard as Jetsam resolves (lands
                // can't be cast, 305.9; timing ignored).
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(
                        Effect::may_cast(
                            Objects::Matching(
                                ObjectFilter::card_in_graveyard().controlled_by_that_player(),
                            ),
                            true,
                        )
                        .exiled_instead_of_graveyard(),
                    ),
                },
            ]),
        ),
    )
}
