use crate::helpers::*;
use crate::ids::WAND_OF_WONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wand of Wonder: {4}, {T}: Roll a d20. Each opponent exiles cards from the top of their library until they exile an instant or sorcery card, then shuffles the rest into their library. You may cast up to X instant and/or sorcery spells from among cards exiled this way without paying their mana costs.
// 1—9 | X is one.
// 10—19 | X is two.
// 20 | X is three.
pub fn card() -> CardDefinition {
    let types = [CardType::Instant, CardType::Sorcery];
    let casting_up_to = |x: u32| {
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::ExileFromTopUntil {
                        player: PlayerRef::ThatPlayer,
                        until: ExileUntil::Matching(
                            ObjectFilter::in_zone(FilterZone::Any).any_type(&types),
                        ),
                        with_source: false,
                    }
                    .joining("exiled"),
                    // Only the last one can be an instant or sorcery card.
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .among(Objects::named("exiled"))
                                .except(ObjectFilter::card_in_exile().any_type(&types)),
                        ),
                        position: LibraryPosition::Shuffled,
                    },
                ])),
            },
            Effect::CastAnyNumber {
                what: Objects::Matching(
                    ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                ),
                free: true,
                max: Some(x),
                play_lands: false,
                spells: Some(ObjectFilter::spell().any_type(&types)),
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
            },
        ])
    };
    CardDefinition::artifact(WAND_OF_WONDER, "Wand of Wonder", "{3}{R}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            // The table says only what X is, so each row is the whole text
            // with its X (rule 706.3b: part of the same ability).
            Effect::roll_die(
                20,
                vec![
                    (1, 9, casting_up_to(1)),
                    (10, 19, casting_up_to(2)),
                    (20, 20, casting_up_to(3)),
                ],
            ),
        )
        .with_text("{4}, {T}: Roll a d20. Each opponent exiles cards from the top of their library until they exile an instant or sorcery card, then shuffles the rest into their library. You may cast up to X instant and/or sorcery spells from among cards exiled this way without paying their mana costs.\n1—9 | X is one.\n10—19 | X is two.\n20 | X is three."),
    )
}
