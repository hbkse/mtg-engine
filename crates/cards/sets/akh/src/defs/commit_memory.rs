use crate::helpers::*;
use crate::ids::COMMIT_MEMORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Commit // Memory
// Commit ({3}{U}, Instant): Put target spell or nonland permanent into its owner's library second from the top.
// Memory ({4}{U}{U}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Each player shuffles their hand and graveyard into their library, then draws seven cards.
pub fn card() -> CardDefinition {
    let id = COMMIT_MEMORY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Commit", "{3}{U}").spell(
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::spell(), nonland_permanent()]),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::NthFromTop(2),
            },
        ),
        CardDefinition::sorcery(id, "Memory", "{4}{U}{U}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                                vec![
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ],
                            )),
                            position: LibraryPosition::Shuffled,
                        }),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(7),
                    },
                ]),
            ),
    )
}
