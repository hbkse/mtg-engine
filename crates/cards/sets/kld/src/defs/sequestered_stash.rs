use crate::helpers::*;
use crate::ids::SEQUESTERED_STASH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Sequestered Stash: {T}: Add {C}.
// {4}, {T}, Sacrifice this land: Mill five cards. Then you may put an artifact card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::land(SEQUESTERED_STASH, "Sequestered Stash")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(5),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::choose_objects(
                                PlayerRef::Controller,
                                ObjectFilter::card_in_graveyard()
                                    .you_own()
                                    .with_type(CardType::Artifact),
                                1,
                            ).named("chosen"),
                            Effect::PutIntoLibrary {
                                what: Objects::named("chosen"),
                                position: LibraryPosition::Top,
                            },
                        ])),
                    },
                ]),
            )
            .with_text("{4}, {T}, Sacrifice this land: Mill five cards. Then you may put an artifact card from your graveyard on top of your library."),
        )
}
